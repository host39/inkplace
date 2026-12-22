use std::fmt;

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::library::SourceKindDto;

/// A server people can connect their account on.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct CloudServerDto {
    pub id: String,
    pub name: String,
    pub kind: SourceKindDto,
    pub url: String,
    pub sign_in_methods: Vec<SignInMethodDto>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum SignInMethodDto {
    /// The person agrees on a page of their server while the app polls for the result.
    Browser,
    /// The server sends the person back to `/connections/callback` with a code.
    Oauth,
}

/// A connected account. Its id is also the id of its source.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ConnectionDto {
    pub id: String,
    pub server_id: String,
    pub account_name: String,
    /// RFC 3339.
    pub created_at: String,
}

/// An app password the person made on the server.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ConnectRequest {
    pub server_id: String,
    pub username: String,
    pub password: String,
}

impl fmt::Debug for ConnectRequest {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ConnectRequest")
            .field("server_id", &self.server_id)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct StartSignInRequest {
    pub server_id: String,
    pub method: SignInMethodDto,
}

/// Open `url` for the person. With a `ticket`, ask for the result every `intervalSeconds`.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct StartedSignInDto {
    pub url: String,
    /// The code the page shows or asks for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ticket: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interval_seconds: Option<u64>,
}

#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PollSignInRequest {
    pub ticket: String,
}

/// The query of the address the server sent the person back to.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct FinishSignInRequest {
    pub state: String,
    pub code: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SignInResult {
    /// Absent until the person has agreed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connection: Option<ConnectionDto>,
}
