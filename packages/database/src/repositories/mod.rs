//! `sqlx` implementations of the repository traits (ports) defined in `inkspace-core`.
//!
//! One module per aggregate, re-exported here. Map driver errors with
//! `DomainError::internal("database.<area>.<operation>.failed", error)`.

mod sqlx_connection_repository;
mod sqlx_edit_repository;
mod sqlx_encrypted_file_repository;
mod sqlx_opened_repository;
#[cfg(test)]
mod testing;
mod time;

pub use crate::repositories::sqlx_connection_repository::SqlxConnectionRepository;
pub use crate::repositories::sqlx_edit_repository::SqlxEditRepository;
pub use crate::repositories::sqlx_encrypted_file_repository::SqlxEncryptedFileRepository;
pub use crate::repositories::sqlx_opened_repository::SqlxOpenedRepository;
