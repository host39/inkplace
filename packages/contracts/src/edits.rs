use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// A file in a source.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct PlaceDto {
    pub source_id: String,
    pub path: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct OpenEditRequest {
    pub source_id: String,
    pub path: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum AccessDto {
    Edit,
    View,
}

/// What to tell the person about their access.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum AccessNotice {
    /// View: the person may only read the file.
    NoPermission,
    /// View: someone else is editing the file.
    Locked,
    /// View: the editor cannot change this type of file.
    Format,
    /// Edit: nothing keeps others from changing the file at the same time.
    NotProtected,
}

/// A document that is or was open in the editor.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct EditDto {
    pub id: String,
    /// Where the document is saved.
    pub place: PlaceDto,
    /// Whether the editor can still save it.
    pub is_open: bool,
    /// When the file last got changes from the editor, in RFC 3339.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_at: Option<String>,
    /// Changes that have not reached the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unsaved: Option<UnsavedDto>,
    /// The copy that got the changes instead of the file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saved_as: Option<PlaceDto>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct UnsavedDto {
    pub reason: UnsavedReasonDto,
    /// RFC 3339.
    pub since: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum UnsavedReasonDto {
    /// The source does not answer. Inkspace keeps trying.
    Unavailable,
    /// The file was changed elsewhere.
    Changed,
    /// The file was deleted or moved.
    Missing,
    /// Someone else holds a lock on the file.
    Locked,
    /// The source does not accept the file.
    Refused,
}

/// Send the browser to `editorUrl` with a form post of `access_token` and `access_token_ttl`.
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct OpenEditDto {
    pub edit: EditDto,
    pub editor_url: String,
    pub access_token: String,
    /// When the token ends, in milliseconds since 1970, as the editor expects it.
    pub access_token_ttl: u64,
    pub access: AccessDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<AccessNotice>,
    /// Who is editing the file, when the source tells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked_by: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum ConflictChoiceDto {
    /// Replace what the file holds now.
    Overwrite,
    /// Keep both: put the changes in a copy next to the file.
    Copy,
    /// Drop the changes. Open the document again to see what the file holds now.
    Discard,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ResolveEditRequest {
    pub choice: ConflictChoiceDto,
}
