//! The RSAuth adapter: who a request acts for, and accounts for work without a request.

use std::sync::Arc;
use std::time::SystemTime;

use async_trait::async_trait;
use axum::extract::FromRequestParts;
use axum::http::StatusCode;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use inkspace_core::{Accounts, Caller, DomainError, DomainResult};
use inkspace_middleware::HttpError;
use jiff::Timestamp;
use rsauth::{AuthError, AuthService, AuthUser, Role, User, UserId, bearer};
use uuid::Uuid;

use crate::config::AppState;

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

/// Checks sessions outside the guard.
#[derive(Clone)]
pub struct Sessions(pub Arc<AuthService>);

/// The session of a request whose body the handler reads. It can end while the body arrives.
#[derive(Clone)]
pub struct Session {
    sessions: Sessions,
    token: String,
}

impl Session {
    /// Fails once the session has ended.
    pub async fn check(&self) -> Result<(), HttpError> {
        self.sessions.0.verify(&self.token).await.map_err(refuse)?;
        Ok(())
    }
}

impl FromRequestParts<AppState> for Session {
    type Rejection = HttpError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts.headers.get(AUTHORIZATION);
        let token = header
            .and_then(|value| value.to_str().ok())
            .and_then(bearer)
            .ok_or_else(|| refuse(AuthError::Unauthorized))?;
        Ok(Self {
            sessions: state.sessions.clone(),
            token: token.to_owned(),
        })
    }
}

fn refuse(error: AuthError) -> HttpError {
    match StatusCode::from_u16(error.status()) {
        Ok(status) if status.is_client_error() => {
            HttpError::status(status, &error.public_message(), error.code())
        }
        _ => DomainError::internal("api.session.check.failed", error).into(),
    }
}

/// Looks accounts up through RSAuth.
pub struct Directory(pub Arc<AuthService>);

impl Directory {
    async fn user(&self, user_id: Uuid) -> DomainResult<Option<User>> {
        let users = self.0.users(&[UserId::from(user_id)]).await;
        let users = users.map_err(|error| DomainError::internal("api.accounts.find.failed", error));
        Ok(users?.pop())
    }
}

fn caller(user: &User) -> Caller {
    Caller {
        user_id: user.id.as_uuid(),
        name: user.display_name.to_string(),
        is_admin: user.role == Role::Administrator,
    }
}

#[async_trait]
impl Accounts for Directory {
    async fn find(&self, user_id: Uuid) -> DomainResult<Option<Caller>> {
        Ok(self.user(user_id).await?.as_ref().map(caller))
    }

    async fn admit(&self, user_id: Uuid, given_at: SystemTime) -> DomainResult<Option<Caller>> {
        let given_at = Timestamp::try_from(given_at)
            .map_err(|error| DomainError::internal("api.accounts.time.invalid", error))?;
        let user = self.user(user_id).await?;
        Ok(user
            .filter(|user| user.admits(given_at))
            .as_ref()
            .map(caller))
    }
}
