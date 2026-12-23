use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// The document server that the operator set up.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct EditorStatusDto {
    /// `false` when no editor is set up. Documents can then be stored but not opened.
    pub is_set_up: bool,
    /// Whether it answered just now.
    pub is_connected: bool,
    /// Where people reach it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// Extensions of the files it changes.
    pub editable: Vec<String>,
    /// Extensions of the files it only shows.
    pub viewable: Vec<String>,
}

/// A certificate the operator listed for a server, trusted for that server only.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct CertificateDto {
    pub server_name: String,
    pub server_url: String,
    pub subject: String,
    pub issuer: String,
    /// SHA-256.
    pub fingerprint: String,
    /// RFC 3339.
    pub expires_at: String,
}
