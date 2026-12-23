use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::errors::DomainResult;

/// The pages of the editor for one document. `None` where the editor cannot do that with the
/// type of file.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EditorAction {
    pub edit: Option<String>,
    pub view: Option<String>,
}

/// What the document server says about itself. Extensions are lowercase and sorted.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct EditorInfo {
    /// Where people reach it.
    pub address: String,
    pub editable: Vec<String>,
    /// Those it only shows.
    pub viewable: Vec<String>,
}

/// The document server.
#[async_trait]
pub trait Editor: Send + Sync {
    async fn action(&self, extension: &str, edit_id: Uuid) -> DomainResult<EditorAction>;

    /// Asks the document server now.
    async fn check(&self) -> DomainResult<EditorInfo>;
}
