use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// What this server offers for end-to-end encryption.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct EncryptionDto {
    /// `false` when people cannot turn encryption on.
    pub is_available: bool,
    /// Where the editor that runs in the browser is. Encrypted documents can only be downloaded
    /// without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub editor_url: Option<String>,
}

/// A file that only the browser of its owner can read.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct EncryptedFileDto {
    pub id: String,
    pub revision: i64,
    /// Id of the key that sealed the file.
    pub kid: String,
    pub sealed: String,
}

/// Content that waits for the file it belongs to.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct EncryptedContentDto {
    pub content_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SaveEncryptedFileRequest {
    /// The revision this one follows. Absent for a new file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<i64>,
    pub content_id: String,
    pub kid: String,
    pub sealed: String,
    /// The plain file in Inkspace Storage that this one was made from. It is deleted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replaces: Option<String>,
}
