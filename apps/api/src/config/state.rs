use std::sync::Arc;

use inkspace_contracts::CertificateDto;
use inkspace_core::{
    AssistantService, ConnectionService, EditService, EncryptedFileService, LibraryService,
    SearchService, SourceMonitor,
};
use inkspace_database::DbPool;

use crate::config::AppConfig;
use crate::helpers::auth::Sessions;

/// Shared state handed to every handler via `State<AppState>`.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<AppConfig>,
    pub db: DbPool,
    pub sessions: Sessions,
    pub library: Arc<LibraryService>,
    pub monitor: Arc<SourceMonitor>,
    pub search: Arc<SearchService>,
    /// `None` when the operator set up no language model.
    pub assistant: Option<Arc<AssistantService>>,
    /// What the operator trusts besides the authorities of the system.
    pub certificates: Arc<[CertificateDto]>,
    pub connections: Arc<ConnectionService>,
    pub edits: Arc<EditService>,
    pub encrypted: Arc<EncryptedFileService>,
    /// Whether people can turn end-to-end encryption on (`AUTH_VAULT`).
    pub has_vaults: bool,
}
