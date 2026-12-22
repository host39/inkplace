use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::editing::entities::Spooled;
use crate::domains::library::ByteStream;
use crate::shared::errors::DomainResult;

/// Keeps content on the disk of the service while it is on its way.
#[async_trait]
pub trait SpoolStore: Send + Sync {
    /// Returns once the content is safely on the disk.
    async fn receive(&self, content: ByteStream) -> DomainResult<Spooled>;

    /// The stream stays readable after [`SpoolStore::remove`].
    async fn open(&self, id: Uuid) -> DomainResult<ByteStream>;

    async fn remove(&self, id: Uuid) -> DomainResult<()>;

    /// Removes old content that is not in `keep`, left behind by a crash.
    async fn prune(&self, keep: &[Uuid]) -> DomainResult<()>;
}
