use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::library::entities::{DocumentPath, Opened, SourceId};
use crate::shared::errors::DomainResult;

/// What each person opened last. It keeps the newest few hundred per person.
#[async_trait]
pub trait OpenedRepository: Send + Sync {
    /// Newest first.
    async fn list(&self, user_id: Uuid) -> DomainResult<Vec<Opened>>;

    async fn record(&self, user_id: Uuid, opened: &Opened) -> DomainResult<()>;

    /// Forgets one document, or a whole source without a `path`.
    async fn forget(
        &self,
        user_id: Uuid,
        source: &SourceId,
        path: Option<&DocumentPath>,
    ) -> DomainResult<()>;
}
