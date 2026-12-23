//! Documents and the places they live in: files on the service, folders of the server, and accounts
//! on other servers. Every place is a [`Source`].

pub mod entities;
pub mod error;
pub mod repositories;
pub mod services;

pub use crate::domains::library::entities::{
    DocumentKind, DocumentPath, Entry, Opened, STAGING_PREFIX, SourceId, SourceInfo, SourceKind,
    extension,
};
pub use crate::domains::library::repositories::{
    ByteStream, DocumentFilter, LocalFiles, Locking, OpenFile, OpenedRepository, Replace, Source,
};
pub use crate::domains::library::services::{
    Counts, Found, LibraryService, Listing, SourceCatalog, SourceCheck, SourceMonitor,
    SourceStatus, check_document,
};
