use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::errors::DomainResult;

/// What the service knows about end-to-end encryption: which key is the current one of an account,
/// but never the key itself.
#[async_trait]
pub trait Encryption: Send + Sync {
    /// Lets an encrypted account keep only what its current key sealed, and any other account only
    /// plain files (`None`).
    async fn admit(&self, user_id: Uuid, kid: Option<&str>) -> DomainResult<()>;
}
