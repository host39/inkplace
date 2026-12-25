use std::time::SystemTime;

use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::errors::DomainResult;

/// The signed-in person a request acts for.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Caller {
    pub user_id: Uuid,
    pub name: String,
    pub is_admin: bool,
}

/// Looks people up outside their own requests.
#[async_trait]
pub trait Accounts: Send + Sync {
    async fn find(&self, user_id: Uuid) -> DomainResult<Option<Caller>>;

    /// The person, while what they were given at `given_at` still counts. A new password and a
    /// disabled account end it.
    async fn admit(&self, user_id: Uuid, given_at: SystemTime) -> DomainResult<Option<Caller>>;
}
