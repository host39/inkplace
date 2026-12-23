//! Domain layer: entities, services, repository ports, and shared errors.
//!
//! Add business domains under `src/domains/<name>/` and re-export them here.
//! See `docs/adr/001-domain-driven-design.md` for the layout and workflow.
//!
//! This crate must not depend on HTTP, database, or logging implementations.

pub mod domains;
pub mod ports;
pub mod shared;
#[cfg(any(test, feature = "testing"))]
pub mod testing;

// Questions and filters in plain language
pub use crate::domains::assistant::{Answer, AssistantService, LanguageModel, SmartFilter};
// Accounts on Nextcloud and OxiCloud servers
pub use crate::domains::connections::{
    AppPassword, CloudGateway, CloudServer, Connection, ConnectionRepository, ConnectionService,
    Credential, CredentialSource, OAuthClient, RemoteAccount, ServerKind, SignInMethod,
    SignInOutcome, StartedGrant, StartedSignIn, TokenGrant,
};
// Documents that are open in the editor
pub use crate::domains::editing::{
    Access, Base, ConflictChoice, Edit, EditGrant, EditRepository, EditService, Editor,
    EditorAction, EditorInfo, EditorLock, FileInfo, LockRequest, LockResult, OpenEdit, PutResult,
    SourceLock, SpoolStore, Spooled, Unsaved, UnsavedReason, ViewReason,
};
// Files that only their owner can read
pub use crate::domains::encrypted::{
    EncryptedFile, EncryptedFileRepository, EncryptedFileService, SealedRecord,
};
// Documents and where they live
pub use crate::domains::library::{
    ByteStream, Counts, DocumentFilter, DocumentKind, DocumentPath, Entry, Found, LibraryService,
    Listing, LocalFiles, Locking, OpenFile, Opened, OpenedRepository, Replace, STAGING_PREFIX,
    Source, SourceCatalog, SourceCheck, SourceId, SourceInfo, SourceKind, SourceMonitor,
    SourceStatus, error, extension,
};
// What is written in documents
pub use crate::domains::search::{
    Hit, Passage, Passages, SearchQuery, SearchResults, SearchService, Snippet, TextReader,
};
// Ports (interfaces implemented by adapters in other crates)
pub use crate::ports::accounts::{Account, Accounts, Caller};
pub use crate::ports::encryption::Encryption;
pub use crate::ports::logger::LogLevel;
pub use crate::ports::secret_cipher::SecretCipher;
// Shared errors and types
pub use crate::shared::errors::{BoxError, Context, DomainError, DomainResult};
pub use crate::shared::types::Environment;
