//! Inkspace Storage of an account that is encrypted end to end. The browser seals names and content, so the
//! service only stores and hands out what it cannot read.

pub mod entities;
pub mod repositories;
pub mod services;

pub use crate::domains::encrypted::entities::{EncryptedFile, SealedRecord};
pub use crate::domains::encrypted::repositories::EncryptedFileRepository;
pub use crate::domains::encrypted::services::EncryptedFileService;
