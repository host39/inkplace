//! Accounts that people connected on Nextcloud and OxiCloud servers.

pub mod entities;
pub mod repositories;
pub mod services;

pub use crate::domains::connections::entities::{
    AppPassword, CloudServer, Connection, Credential, OAuthClient, RemoteAccount, ServerKind,
    TokenGrant,
};
pub use crate::domains::connections::repositories::{
    CloudGateway, ConnectionRepository, CredentialSource, StartedGrant,
};
pub use crate::domains::connections::services::{
    ConnectionService, SignInMethod, SignInOutcome, StartedSignIn,
};
