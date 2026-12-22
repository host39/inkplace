mod connection_service;
mod stored_credential;

pub use crate::domains::connections::services::connection_service::{
    ConnectionService, SignInMethod, SignInOutcome, StartedSignIn,
};

#[cfg(test)]
mod tests;
