use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::encrypted::entities::EncryptedFile;
use crate::shared::errors::DomainResult;

/// Encrypted files of every person.
#[async_trait]
pub trait EncryptedFileRepository: Send + Sync {
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<EncryptedFile>>;

    async fn find(&self, user_id: Uuid, id: Uuid) -> DomainResult<Option<EncryptedFile>>;

    /// Stores revision 1 of a new file, or any later one over the revision right before it.
    /// `false` when something else is there.
    async fn save(&self, file: &EncryptedFile) -> DomainResult<bool>;

    /// `false` when the file has another revision or is gone.
    async fn delete(&self, user_id: Uuid, id: Uuid, revision: i64) -> DomainResult<bool>;

    /// The content that files of anyone use.
    async fn list_content(&self) -> DomainResult<Vec<Uuid>>;
}
