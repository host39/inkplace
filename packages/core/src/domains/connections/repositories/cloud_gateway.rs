use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;

use crate::domains::connections::entities::{CloudServer, Credential, RemoteAccount, TokenGrant};
use crate::domains::library::{Source, SourceInfo};
use crate::shared::errors::DomainResult;

/// A sign-in that the person finishes in their browser while Inkspace asks for the result.
#[derive(Clone, Eq, PartialEq)]
pub struct StartedGrant {
    /// The page the person opens.
    pub url: String,
    /// The code that page shows or asks for.
    pub user_code: Option<String>,
    pub interval: Duration,
    /// Proves to the server that the result is ours.
    pub secret: String,
}

/// Talks to Nextcloud and OxiCloud servers.
#[async_trait]
pub trait CloudGateway: Send + Sync {
    async fn start(&self, server: &CloudServer) -> DomainResult<StartedGrant>;

    /// `None` until the person has agreed.
    async fn poll(&self, server: &CloudServer, secret: &str) -> DomainResult<Option<Credential>>;

    /// The page where the person agrees to an OAuth2 sign-in.
    fn authorize_url(&self, server: &CloudServer, state: &str) -> DomainResult<String>;

    /// Trades the code of an OAuth2 sign-in.
    async fn exchange(&self, server: &CloudServer, code: &str) -> DomainResult<Credential>;

    /// Replaces a pair of tokens. The old pair stops working.
    async fn refresh(&self, server: &CloudServer, tokens: &TokenGrant) -> DomainResult<TokenGrant>;

    /// Makes the credential useless on the server.
    async fn revoke(&self, server: &CloudServer, credential: &Credential) -> DomainResult<()>;

    /// Checks a credential by asking whose it is.
    async fn account(
        &self,
        server: &CloudServer,
        credential: &Credential,
    ) -> DomainResult<RemoteAccount>;

    /// The files of an account.
    fn source(
        &self,
        server: &CloudServer,
        info: SourceInfo,
        account: &RemoteAccount,
        credentials: Arc<dyn CredentialSource>,
    ) -> Arc<dyn Source>;
}

/// The credential of one connection, renewed when the server stops accepting it.
#[async_trait]
pub trait CredentialSource: Send + Sync {
    async fn current(&self) -> DomainResult<Credential>;

    /// What to use instead of `rejected`. `None` when only the person can sign in again.
    async fn renew(&self, rejected: &Credential) -> DomainResult<Option<Credential>>;
}
