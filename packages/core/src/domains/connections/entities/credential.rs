use std::fmt;

use serde::{Deserialize, Serialize};

/// What proves to another server that Inkspace may act for a person.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Credential {
    AppPassword(AppPassword),
    Tokens(TokenGrant),
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct AppPassword {
    pub username: String,
    pub password: String,
}

/// A short-lived access token and the token that replaces both.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct TokenGrant {
    pub access: String,
    pub refresh: String,
}

impl fmt::Debug for AppPassword {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AppPassword")
            .field("username", &self.username)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for TokenGrant {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("TokenGrant").finish_non_exhaustive()
    }
}
