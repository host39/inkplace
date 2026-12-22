use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum SourceKindDto {
    /// Files a person uploaded to Inkspace.
    MyFiles,
    /// A folder of the server.
    Folder,
    Nextcloud,
    #[serde(rename = "oxicloud")]
    OxiCloud,
}

/// A place documents live in.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SourceDto {
    pub id: String,
    pub name: String,
    pub kind: SourceKindDto,
    /// `false` when nothing in the source can be changed through Inkspace.
    pub is_writable: bool,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "snake_case")]
pub enum DocumentKindDto {
    Document,
    Spreadsheet,
    Presentation,
}

/// A folder or document in a source.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct EntryDto {
    pub source_id: String,
    /// Where it is in the source: names joined with `/`.
    pub path: String,
    pub name: String,
    /// Absent for a folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<DocumentKindDto>,
    pub is_folder: bool,
    /// Bytes. `0` for a folder.
    pub size: u64,
    /// RFC 3339.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<String>,
    pub can_write: bool,
}

/// Whether a source contributed to a list.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SourceStatusDto {
    pub source: SourceDto,
    /// Why its documents are missing, for people to read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// For example `SOURCE_UNAVAILABLE` or `SOURCE_SIGN_IN_EXPIRED`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// Documents from every source that answered, newest first.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct DocumentsDto {
    pub documents: Vec<EntryDto>,
    pub sources: Vec<SourceStatusDto>,
}

/// A link copied from the web interface of a connected server.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct ResolveLinkRequest {
    pub url: String,
}
