//! The RSAuth adapter for end-to-end encryption.

use std::sync::Arc;

use async_trait::async_trait;
use inkspace_core::{DomainError, DomainResult, Encryption};
use rsauth::{RsAuth, VaultService, admit};
use uuid::Uuid;

/// Knows the current key of an account by its id.
pub struct Vaults {
    /// `None` when `AUTH_VAULT` is off, so that no account is encrypted.
    service: Option<Arc<VaultService>>,
}

impl Vaults {
    pub fn new(auth: &RsAuth) -> Self {
        Self {
            service: auth.vault().cloned(),
        }
    }
}

#[async_trait]
impl Encryption for Vaults {
    async fn admit(&self, user_id: Uuid, kid: Option<&str>) -> DomainResult<()> {
        let status = match &self.service {
            Some(service) => service
                .status(user_id.into())
                .await
                .map_err(|error| DomainError::internal("api.encryption.status.failed", error))?,
            None => None,
        };
        admit(status.as_ref(), kid)
            .map_err(|refusal| DomainError::business_rule(refusal.to_string(), refusal.code()))
    }
}
