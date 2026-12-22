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

/// The document server.
#[async_trait]
pub trait Editor: Send + Sync {
    async fn action(&self, extension: &str, edit_id: Uuid) -> DomainResult<EditorAction>;
}
