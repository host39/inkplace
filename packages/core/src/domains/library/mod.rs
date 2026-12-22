//! Documents and the places they live in: files on the service, folders of the server, and accounts
//! on other servers. Every place is a [`Source`].

pub mod entities;
pub mod error;
pub mod repositories;
pub mod services;

pub use crate::domains::library::entities::{
    DocumentKind, DocumentPath, Entry, STAGING_PREFIX, SourceId, SourceInfo, SourceKind, extension,
};
pub use crate::domains::library::repositories::{
    ByteStream, DocumentFilter, LocalFiles, Locking, OpenFile, Replace, Source,
};
pub use crate::domains::library::services::{
    Found, LibraryService, Listing, SourceCatalog, SourceStatus, check_document,
};
