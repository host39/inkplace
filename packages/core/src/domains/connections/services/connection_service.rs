use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::domains::connections::entities::{AppPassword, CloudServer, Connection, Credential};
use crate::domains::connections::repositories::{CloudGateway, ConnectionRepository};
use crate::domains::connections::services::stored_credential::{StoredCredential, Vault};
use crate::domains::library::error::SIGN_IN_EXPIRED;
use crate::domains::library::{Source, SourceId, SourceInfo};
use crate::ports::accounts::Caller;
use crate::ports::secret_cipher::SecretCipher;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::keyed_locks::KeyedLocks;

/// How long a person has to finish a sign-in in their browser.
const SIGN_IN_TIME: Duration = Duration::from_secs(20 * 60);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SignInMethod {
    /// The person agrees on a page of their server while Inkspace waits for the result.
    Browser,
    /// OAuth2: the server sends the person back to Inkspace with a code.
    OAuth,
}

#[derive(Clone, Eq, PartialEq)]
pub enum StartedSignIn {
    /// Hand `ticket` to [`ConnectionService::poll`] every `interval`.
    Poll {
        url: String,
        user_code: Option<String>,
        interval: Duration,
        ticket: String,
    },
    /// The server returns the person with a code and a state for [`ConnectionService::finish`].
    Redirect { url: String },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SignInOutcome {
    Pending,
    Connected(Connection),
}

/// What a sign-in has to remember. It travels through the browser, sealed for one person.
#[derive(Deserialize, Serialize)]
struct Ticket {
    server: String,
    secret: String,
    expires_at: u64,
}

/// Connects people's accounts on other servers and opens the files in them.
pub struct ConnectionService {
    servers: Vec<CloudServer>,
    vault: Arc<Vault>,
}

impl ConnectionService {
    pub fn new(
        servers: Vec<CloudServer>,
        repository: Arc<dyn ConnectionRepository>,
        gateway: Arc<dyn CloudGateway>,
        cipher: Arc<dyn SecretCipher>,
    ) -> Self {
        Self {
            servers,
            vault: Arc::new(Vault {
                repository,
                gateway,
                cipher,
                renewals: KeyedLocks::default(),
            }),
        }
    }

    /// The servers a person can connect to.
    pub fn servers(&self) -> &[CloudServer] {
        &self.servers
    }

    /// The server a link leads to.
    pub fn server_of(&self, link: &str) -> Option<&CloudServer> {
        self.servers
            .iter()
            .find(|server| server.strip(link).is_some())
    }

    pub async fn list(&self, caller: &Caller) -> DomainResult<Vec<Connection>> {
        self.vault.repository.list(caller.user_id).await
    }

    pub async fn start(
        &self,
        caller: &Caller,
        server_id: &str,
        method: SignInMethod,
    ) -> DomainResult<StartedSignIn> {
        let server = self.server(server_id)?;
        match method {
            SignInMethod::Browser => {
                let grant = self.vault.gateway.start(server).await?;
                Ok(StartedSignIn::Poll {
                    url: grant.url,
                    user_code: grant.user_code,
                    interval: grant.interval,
                    ticket: self.ticket(caller, server, grant.secret, "poll")?,
                })
            }
            SignInMethod::OAuth => {
                let state = self.ticket(caller, server, String::new(), "oauth")?;
                let url = self.vault.gateway.authorize_url(server, &state)?;
                Ok(StartedSignIn::Redirect { url })
            }
        }
    }

    /// Asks whether the person has agreed yet.
    pub async fn poll(&self, caller: &Caller, ticket: &str) -> DomainResult<SignInOutcome> {
        let ticket = self.read_ticket(caller, ticket, "poll")?;
        let server = self.server(&ticket.server)?;
        match self.vault.gateway.poll(server, &ticket.secret).await? {
            Some(credential) => self
                .adopt(caller, server, credential)
                .await
                .map(SignInOutcome::Connected),
            None => Ok(SignInOutcome::Pending),
        }
    }

    /// Completes an OAuth2 sign-in. `state` only works for the person who started it, so nobody
    /// can be tricked into connecting someone else's account.
    pub async fn finish(
        &self,
        caller: &Caller,
        state: &str,
        code: &str,
    ) -> DomainResult<Connection> {
        let ticket = self.read_ticket(caller, state, "oauth")?;
        let server = self.server(&ticket.server)?;
        let credential = self.vault.gateway.exchange(server, code).await?;
        self.adopt(caller, server, credential).await
    }

    /// Keeps a credential the server just made for Inkspace. When that fails, nobody else knows it,
    /// so it must not stay valid.
    async fn adopt(
        &self,
        caller: &Caller,
        server: &CloudServer,
        credential: Credential,
    ) -> DomainResult<Connection> {
        let stored = self.store(caller, server, credential.clone()).await;
        if stored.is_err() {
            self.revoke(server, &credential).await;
        }
        stored
    }

    /// Connects with an app password the person made on the server.
    pub async fn connect(
        &self,
        caller: &Caller,
        server_id: &str,
        password: AppPassword,
    ) -> DomainResult<Connection> {
        let server = self.server(server_id)?;
        self.store(caller, server, Credential::AppPassword(password))
            .await
            .map_err(|error| match error.code() {
                SIGN_IN_EXPIRED => DomainError::business_rule(
                    format!(
                        "'{}' does not accept this username and app password.",
                        server.name
                    ),
                    "APP_PASSWORD_REFUSED",
                ),
                _ => error,
            })
    }

    /// Forgets the credential, and revokes it when the server can be reached.
    pub async fn disconnect(&self, caller: &Caller, id: Uuid) -> DomainResult<()> {
        let _turn = self.vault.renewals.lock(id).await;
        let connection = self
            .owned(caller, id)
            .await?
            .ok_or_else(|| DomainError::not_found("Connection", id))?;
        self.vault.repository.delete(id).await?;
        if let (Ok(server), Some(credential)) = (
            self.server(&connection.server_id),
            self.vault.open(&connection),
        ) {
            self.revoke(server, &credential).await;
        }
        Ok(())
    }

    /// The files of every connected account.
    pub async fn sources(&self, caller: &Caller) -> DomainResult<Vec<Arc<dyn Source>>> {
        let connections = self.list(caller).await?;
        Ok(connections
            .iter()
            .filter_map(|connection| self.open(connection))
            .collect())
    }

    /// The files of the accounts a person connected on one server.
    pub async fn sources_on(
        &self,
        caller: &Caller,
        server_id: &str,
    ) -> DomainResult<Vec<Arc<dyn Source>>> {
        let mut connections = self.list(caller).await?;
        connections.retain(|connection| connection.server_id == server_id);
        Ok(connections
            .iter()
            .filter_map(|connection| self.open(connection))
            .collect())
    }

    pub async fn source(&self, caller: &Caller, id: Uuid) -> DomainResult<Option<Arc<dyn Source>>> {
        let connection = self.owned(caller, id).await?;
        Ok(connection.and_then(|connection| self.open(&connection)))
    }

    /// `None` when the operator no longer lists the server.
    fn open(&self, connection: &Connection) -> Option<Arc<dyn Source>> {
        let server = self.server(&connection.server_id).ok()?;
        let info = SourceInfo {
            id: SourceId::connection(connection.id),
            name: server.name.clone(),
            kind: server.kind.into(),
            account: Some(connection.account.name.clone()),
            address: Some(server.public_url.clone()),
            is_writable: true,
        };
        let credentials = Arc::new(StoredCredential {
            vault: Arc::clone(&self.vault),
            server: server.clone(),
            connection: connection.id,
        });
        Some(
            self.vault
                .gateway
                .source(server, info, &connection.account, credentials),
        )
    }

    async fn owned(&self, caller: &Caller, id: Uuid) -> DomainResult<Option<Connection>> {
        let connection = self.vault.repository.find(id).await?;
        Ok(connection.filter(|connection| connection.user_id == caller.user_id))
    }

    /// Checks the credential and keeps it. Signing in to a connected account again replaces its
    /// credential, so its open documents stay open.
    async fn store(
        &self,
        caller: &Caller,
        server: &CloudServer,
        credential: Credential,
    ) -> DomainResult<Connection> {
        let account = self.vault.gateway.account(server, &credential).await?;
        let known = self
            .vault
            .repository
            .find_account(caller.user_id, &server.id, &account.id)
            .await?;
        let _turn = match &known {
            Some(connection) => Some(self.vault.renewals.lock(connection.id).await),
            None => None,
        };
        // A renewal may have replaced its tokens while this waited, or the person disconnected it.
        let known = match known {
            Some(connection) => self.vault.repository.find(connection.id).await?,
            None => None,
        };
        if let Some(mut connection) = known {
            let previous = self.vault.open(&connection);
            connection.credential = self
                .vault
                .seal(connection.id, caller.user_id, &credential)?;
            self.vault
                .repository
                .set_credential(connection.id, &connection.credential)
                .await?;
            if let Some(previous) = previous.filter(|previous| *previous != credential) {
                self.revoke(server, &previous).await;
            }
            return Ok(connection);
        }
        let id = Uuid::new_v4();
        let connection = Connection {
            id,
            user_id: caller.user_id,
            server_id: server.id.clone(),
            account,
            credential: self.vault.seal(id, caller.user_id, &credential)?,
            created_at: SystemTime::now(),
        };
        self.vault.repository.insert(&connection).await?;
        Ok(connection)
    }

    async fn revoke(&self, server: &CloudServer, credential: &Credential) {
        if let Err(error) = self.vault.gateway.revoke(server, credential).await {
            tracing::warn!(server = server.id, error = %error, "connections.revoke.failed");
        }
    }

    fn server(&self, id: &str) -> DomainResult<&CloudServer> {
        self.servers
            .iter()
            .find(|server| server.id == id)
            .ok_or_else(|| DomainError::not_found("Server", id))
    }

    fn ticket(
        &self,
        caller: &Caller,
        server: &CloudServer,
        secret: String,
        purpose: &str,
    ) -> DomainResult<String> {
        let ticket = Ticket {
            server: server.id.clone(),
            secret,
            expires_at: now() + SIGN_IN_TIME.as_secs(),
        };
        let plain = serde_json::to_vec(&ticket)
            .map_err(|error| DomainError::internal("connections.ticket.encode", error))?;
        let sealed = self
            .vault
            .cipher
            .seal(&plain, &ticket_context(caller, purpose))?;
        Ok(BASE64_URL_SAFE_NO_PAD.encode(sealed))
    }

    fn read_ticket(&self, caller: &Caller, text: &str, purpose: &str) -> DomainResult<Ticket> {
        let decode = |text: &str| {
            let sealed = BASE64_URL_SAFE_NO_PAD.decode(text).ok()?;
            let plain = self
                .vault
                .cipher
                .open(&sealed, &ticket_context(caller, purpose))?;
            serde_json::from_slice::<Ticket>(&plain).ok()
        };
        decode(text)
            .filter(|ticket| ticket.expires_at > now())
            .ok_or_else(|| {
                DomainError::new(
                    "This sign-in has expired. Start again.",
                    "SIGN_IN_NOT_FOUND",
                )
            })
    }
}

fn ticket_context(caller: &Caller, purpose: &str) -> String {
    format!("sign-in:{purpose}:{}", caller.user_id)
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}
