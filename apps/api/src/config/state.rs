use std::sync::Arc;

use inkspace_core::{ConnectionService, EditService, LibraryService};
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
}
