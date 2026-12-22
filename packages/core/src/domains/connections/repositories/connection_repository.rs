use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::connections::entities::Connection;
use crate::shared::errors::DomainResult;

#[async_trait]
pub trait ConnectionRepository: Send + Sync {
    /// Oldest first.
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<Connection>>;

    async fn find(&self, id: Uuid) -> DomainResult<Option<Connection>>;

    /// The connection of a person to one account, if there is one.
    async fn find_account(
        &self,
        user_id: Uuid,
        server_id: &str,
        account_id: &str,
    ) -> DomainResult<Option<Connection>>;

    async fn insert(&self, connection: &Connection) -> DomainResult<()>;

    async fn set_credential(&self, id: Uuid, credential: &[u8]) -> DomainResult<()>;

    async fn delete(&self, id: Uuid) -> DomainResult<()>;
}
