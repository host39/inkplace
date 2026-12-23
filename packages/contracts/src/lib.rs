//! Transport contracts: request and response DTOs shared by the API and the web app.
//!
//! - The API serializes these types and documents them in OpenAPI (`utoipa::ToSchema`).
//! - `cargo test -p inkspace-contracts` exports TypeScript bindings to `ts/generated/`, which the
//!   Zod schemas in `ts/index.ts` must satisfy. Run `make contracts` after changing a type.
//!
//! JSON fields are camelCase on the wire. This crate must not depend on core, database, or
//! HTTP framework crates.

pub mod assistant;
pub mod connections;
pub mod edits;
pub mod encryption;
pub mod envelopes;
pub mod error;
pub mod health;
pub mod library;
pub mod server;

pub use crate::assistant::{AnswerDto, AssistantDto, AssistantRequest, SmartFilterDto};
pub use crate::connections::{
    CloudServerDto, ConnectRequest, ConnectionDto, FinishSignInRequest, PollSignInRequest,
    SignInMethodDto, SignInResult, StartSignInRequest, StartedSignInDto,
};
pub use crate::edits::{
    AccessDto, AccessNotice, ConflictChoiceDto, EditDto, OpenEditDto, OpenEditRequest, PlaceDto,
    ResolveEditRequest, UnsavedDto, UnsavedReasonDto,
};
pub use crate::encryption::{
    EncryptedContentDto, EncryptedFileDto, EncryptionDto, SaveEncryptedFileRequest,
};
pub use crate::envelopes::{DetailsResponse, ListResponse};
pub use crate::error::ErrorResponse;
pub use crate::health::{HealthResponse, ReadyResponse};
pub use crate::library::{
    CountsDto, DocumentKindDto, DocumentsDto, EntryDto, ResolveLinkRequest, SearchHitDto,
    SearchResultsDto, SnippetDto, SourceCheckDto, SourceDto, SourceKindDto, SourceStatusDto,
};
pub use crate::server::{CertificateDto, EditorStatusDto};
