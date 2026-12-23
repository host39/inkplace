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
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SourceDto {
    pub id: String,
    pub name: String,
    pub kind: SourceKindDto,
    /// Whose account it is on another server.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account: Option<String>,
    /// Where it is: the address of a server, or a folder for administrators.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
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
    /// When this person last opened it in Inkspace, in RFC 3339.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opened_at: Option<String>,
    /// `false` while its source does not answer. Then its size and time are unknown.
    pub is_reachable: bool,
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

/// Documents from every source. What the person opened last comes first, then the newest.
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

/// How many documents of each kind a source has.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct CountsDto {
    pub documents: u32,
    pub spreadsheets: u32,
    pub presentations: u32,
    /// `false` when the source has more than were counted.
    pub is_complete: bool,
}

/// How a source answered the last time it was asked.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SourceCheckDto {
    pub source_id: String,
    /// From the last time it answered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<CountsDto>,
    /// RFC 3339.
    pub checked_at: String,
    /// The first check it did not answer, in RFC 3339. Absent when it works.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failing_since: Option<String>,
    /// What is wrong, for people to read.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// For example `SOURCE_UNAVAILABLE` or `SOURCE_SIGN_IN_EXPIRED`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

/// The part of a document around the words that were searched for.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SnippetDto {
    pub before: String,
    pub matched: String,
    pub after: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SearchHitDto {
    pub entry: EntryDto,
    /// Absent when the name of the document matches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snippet: Option<SnippetDto>,
}

/// Documents that match a search: by name first, then by content.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct SearchResultsDto {
    pub hits: Vec<SearchHitDto>,
    pub sources: Vec<SourceStatusDto>,
    /// `false` when there was no time to read every document. The next search gets further.
    pub is_complete: bool,
}
