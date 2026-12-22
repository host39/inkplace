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

/// An account as background work and the editor see it, without a session.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Account {
    pub caller: Caller,
    /// `false` for a disabled account.
    pub is_active: bool,
}

/// Looks people up outside their own requests.
#[async_trait]
pub trait Accounts: Send + Sync {
    async fn find(&self, user_id: Uuid) -> DomainResult<Option<Account>>;
}
