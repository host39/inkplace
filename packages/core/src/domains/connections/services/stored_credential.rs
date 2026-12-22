use std::sync::Arc;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::connections::entities::{CloudServer, Connection, Credential};
use crate::domains::connections::repositories::{
    CloudGateway, ConnectionRepository, CredentialSource,
};
use crate::domains::library::error::{SIGN_IN_EXPIRED, sign_in_expired};
use crate::ports::secret_cipher::SecretCipher;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::keyed_locks::KeyedLocks;

/// Seals and opens the credentials of connections.
pub struct Vault {
    pub repository: Arc<dyn ConnectionRepository>,
    pub gateway: Arc<dyn CloudGateway>,
    pub cipher: Arc<dyn SecretCipher>,
    /// One renewal per connection at a time: a server gives new tokens for the old ones only once.
    pub renewals: KeyedLocks<Uuid>,
}

impl Vault {
    /// Binds a sealed credential to its row and its owner.
    pub fn seal(&self, id: Uuid, user_id: Uuid, credential: &Credential) -> DomainResult<Vec<u8>> {
        let plain = serde_json::to_vec(credential)
            .map_err(|error| DomainError::internal("connections.credential.encode", error))?;
        self.cipher.seal(&plain, &context(id, user_id))
    }

    pub fn open(&self, connection: &Connection) -> Option<Credential> {
        let plain = self.cipher.open(
            &connection.credential,
            &context(connection.id, connection.user_id),
        )?;
        serde_json::from_slice(&plain).ok()
    }
}

fn context(id: Uuid, user_id: Uuid) -> String {
    format!("connection:{id}:{user_id}")
}

pub struct StoredCredential {
    pub vault: Arc<Vault>,
    pub server: CloudServer,
    pub connection: Uuid,
}

#[async_trait]
impl CredentialSource for StoredCredential {
    async fn current(&self) -> DomainResult<Credential> {
        self.vault
            .repository
            .find(self.connection)
            .await?
            .and_then(|connection| self.vault.open(&connection))
            .ok_or_else(|| sign_in_expired(&self.server.name))
    }

    async fn renew(&self, rejected: &Credential) -> DomainResult<Option<Credential>> {
        let _turn = self.vault.renewals.lock(self.connection).await;
        let Some(connection) = self.vault.repository.find(self.connection).await? else {
            return Ok(None);
        };
        let Some(current) = self.vault.open(&connection) else {
            return Ok(None);
        };
        if current != *rejected {
            return Ok(Some(current));
        }
        let Credential::Tokens(tokens) = &current else {
            return Ok(None);
        };
        let tokens = match self.vault.gateway.refresh(&self.server, tokens).await {
            Ok(tokens) => tokens,
            Err(error) if error.code() == SIGN_IN_EXPIRED => return Ok(None),
            Err(error) => return Err(error),
        };
        let renewed = Credential::Tokens(tokens);
        let sealed = self
            .vault
            .seal(connection.id, connection.user_id, &renewed)?;
        self.vault
            .repository
            .set_credential(connection.id, &sealed)
            .await?;
        Ok(Some(renewed))
    }
}
