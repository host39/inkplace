//! The RSAuth adapter: who a request acts for, and accounts for work without a request.

use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use inkspace_core::{Account, Accounts, Caller, DomainError, DomainResult};
use rsauth::{AuthError, AuthService, AuthUser, Role, UserId};
use uuid::Uuid;

/// The caller of a route behind RSAuth's guard.
pub struct SignedIn(pub Caller);

impl<S: Send + Sync> FromRequestParts<S> for SignedIn {
    type Rejection = rsauth::HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await?;
        Ok(Self(Caller {
            user_id: user.user_id.as_uuid(),
            name: user.username.to_string(),
            is_admin: user.has_role(Role::Administrator),
        }))
    }
}

/// Looks accounts up through RSAuth.
pub struct Directory(pub Arc<AuthService>);

#[async_trait]
impl Accounts for Directory {
    async fn find(&self, user_id: Uuid) -> DomainResult<Option<Account>> {
        let users = self
            .0
            .users(&[UserId::from(user_id)])
            .await
            .map_err(|error: AuthError| DomainError::internal("api.accounts.find.failed", error))?;
        Ok(users.first().map(|user| Account {
            caller: Caller {
                user_id,
                name: user.display_name.to_string(),
                is_admin: user.role == Role::Administrator,
            },
            is_active: !user.is_disabled() && user.pending_since.is_none(),
        }))
    }
}
