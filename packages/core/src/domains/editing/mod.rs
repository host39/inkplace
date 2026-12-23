//! Documents that are open in the editor, and how their changes get back to where they live.

pub mod entities;
pub mod repositories;
pub mod services;

pub use crate::domains::editing::entities::{
    Access, Base, Edit, EditGrant, EditorLock, SourceLock, Spooled, Unsaved, UnsavedReason,
    ViewReason,
};
pub use crate::domains::editing::repositories::{
    EditRepository, Editor, EditorAction, EditorInfo, SpoolStore,
};
pub use crate::domains::editing::services::{
    ConflictChoice, EditService, FileInfo, LockRequest, LockResult, OpenEdit, PutResult,
};
