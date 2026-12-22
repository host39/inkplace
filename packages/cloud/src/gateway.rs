use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use inkspace_core::{
    CloudGateway, CloudServer, Credential, CredentialSource, DomainError, DomainResult,
    RemoteAccount, ServerKind, Source, SourceInfo, StartedGrant, TokenGrant,
};
use inkspace_security::{ClientError, http_client};
use reqwest::Client;
use tokio::sync::OnceCell;

use crate::source::CloudSource;
use crate::{nextcloud, oxicloud};

/// The servers the operator listed, each with its own client.
pub struct Cloud {
    clients: HashMap<String, Client>,
    /// The page of the web app that OAuth2 sends people back to.
    callback: String,
}

impl Cloud {
    /// `servers` come with the certificate (PEM) to trust for them, if any.
    pub fn new<'a>(
        servers: impl IntoIterator<Item = (&'a CloudServer, Option<&'a [u8]>)>,
        callback: String,
    ) -> Result<Self, ClientError> {
        let clients = servers
            .into_iter()
            .map(|(server, certificate)| {
                Ok((server.id.clone(), http_client(&server.url, certificate)?))
            })
            .collect::<Result<_, ClientError>>()?;
        Ok(Self { clients, callback })
    }

    fn client(&self, server: &CloudServer) -> DomainResult<&Client> {
        self.clients
            .get(&server.id)
            .ok_or_else(|| DomainError::not_found("Server", &server.id))
    }
}

#[async_trait]
impl CloudGateway for Cloud {
    async fn start(&self, server: &CloudServer) -> DomainResult<StartedGrant> {
        let http = self.client(server)?;
        match server.kind {
            ServerKind::Nextcloud => nextcloud::start(http, server).await,
            ServerKind::OxiCloud => oxicloud::start(http, server).await,
        }
    }

    async fn poll(&self, server: &CloudServer, secret: &str) -> DomainResult<Option<Credential>> {
        let http = self.client(server)?;
        match server.kind {
            ServerKind::Nextcloud => nextcloud::poll(http, server, secret).await,
            ServerKind::OxiCloud => oxicloud::poll(http, server, secret).await,
        }
    }

    fn authorize_url(&self, server: &CloudServer, state: &str) -> DomainResult<String> {
        nextcloud::authorize_url(server, state, &self.callback)
    }

    async fn exchange(&self, server: &CloudServer, code: &str) -> DomainResult<Credential> {
        let grant = [
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", &self.callback),
        ];
        nextcloud::tokens(self.client(server)?, server, &grant)
            .await
            .map(Credential::Tokens)
    }

    async fn refresh(&self, server: &CloudServer, tokens: &TokenGrant) -> DomainResult<TokenGrant> {
        let http = self.client(server)?;
        match server.kind {
            ServerKind::Nextcloud => {
                let grant = [
                    ("grant_type", "refresh_token"),
                    ("refresh_token", &tokens.refresh),
                ];
                nextcloud::tokens(http, server, &grant).await
            }
            ServerKind::OxiCloud => oxicloud::refresh(http, server, tokens).await,
        }
    }

    async fn revoke(&self, server: &CloudServer, credential: &Credential) -> DomainResult<()> {
        let http = self.client(server)?;
        match server.kind {
            ServerKind::Nextcloud => nextcloud::revoke(http, server, credential).await,
            ServerKind::OxiCloud => oxicloud::revoke(http, server, credential).await,
        }
    }

    async fn account(
        &self,
        server: &CloudServer,
        credential: &Credential,
    ) -> DomainResult<RemoteAccount> {
        let http = self.client(server)?;
        match server.kind {
            ServerKind::Nextcloud => nextcloud::account(http, server, credential).await,
            ServerKind::OxiCloud => oxicloud::account(http, server, credential).await,
        }
    }

    fn source(
        &self,
        server: &CloudServer,
        info: SourceInfo,
        account: &RemoteAccount,
        credentials: Arc<dyn CredentialSource>,
    ) -> Arc<dyn Source> {
        Arc::new(CloudSource {
            server: server.clone(),
            info,
            account: account.clone(),
            // Every listed server has a client. The default one could only miss a certificate.
            http: self.clients.get(&server.id).cloned().unwrap_or_default(),
            credentials,
            drives: OnceCell::new(),
            has_locks: OnceCell::new(),
        })
    }
}
