use std::sync::Arc;

use inkspace_core::{ConnectionService, EditService, EncryptedFileService, LibraryService};
use inkspace_database::DbPool;

use crate::config::AppConfig;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: DbPool,
    pub library: Arc<LibraryService>,
    pub connections: Arc<ConnectionService>,
    pub edits: Arc<EditService>,
    pub encrypted: Arc<EncryptedFileService>,
    /// Whether people can turn end-to-end encryption on (`AUTH_VAULT`).
    pub has_vaults: bool,
}
