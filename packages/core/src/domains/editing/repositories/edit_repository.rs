use std::time::SystemTime;

use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::editing::entities::{Edit, EditGrant};
use crate::domains::library::{DocumentPath, SourceId};
use crate::shared::errors::DomainResult;

#[async_trait]
pub trait EditRepository: Send + Sync {
    async fn find(&self, id: Uuid) -> DomainResult<Option<Edit>>;

    /// The edit of a file that is not closed.
    async fn find_open(
        &self,
        owner: Option<Uuid>,
        source: &SourceId,
        path: &DocumentPath,
    ) -> DomainResult<Option<Edit>>;

    /// Every edit that is not closed.
    async fn list_open(&self) -> DomainResult<Vec<Edit>>;

    /// The edits a person opened or saved last, newest first, closed ones included.
    async fn list_by_user(&self, user_id: Uuid) -> DomainResult<Vec<Edit>>;

    /// Inserts or replaces the edit.
    async fn save(&self, edit: &Edit) -> DomainResult<()>;

    async fn insert_grant(&self, token_hash: &[u8], grant: &EditGrant) -> DomainResult<()>;

    async fn find_grant(&self, token_hash: &[u8]) -> DomainResult<Option<EditGrant>>;

    /// Deletes grants that have expired and edits closed before `closed_before`.
    async fn purge(&self, closed_before: SystemTime) -> DomainResult<()>;
}
