use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::library::{DocumentKindDto, EntryDto, SourceStatusDto};

/// Whether the operator set up a language model.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct AssistantDto {
    pub is_available: bool,
    /// The name of the model.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
}

/// A question, or the description of a filter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AssistantRequest {
    pub text: String,
}

/// What a sentence asks for, in the terms of a search.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export, optional_fields))]
#[serde(rename_all = "camelCase")]
pub struct SmartFilterDto {
    /// Empty when the filter has no words.
    pub words: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<DocumentKindDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_id: Option<String>,
    /// The first day the file was changed on, as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_from: Option<String>,
    /// The last day the file was changed on, as `YYYY-MM-DD`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed_to: Option<String>,
}

/// An answer from the documents a person can read. Language models make mistakes.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize, ToSchema)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
#[serde(rename_all = "camelCase")]
pub struct AnswerDto {
    /// Plain text. Names may be marked as `**bold**`.
    pub text: String,
    /// The documents the answer refers to.
    pub documents: Vec<EntryDto>,
    pub sources: Vec<SourceStatusDto>,
}
