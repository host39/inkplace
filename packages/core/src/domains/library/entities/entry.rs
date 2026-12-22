use std::time::SystemTime;

use crate::domains::library::entities::{DocumentKind, DocumentPath};

/// A file or folder in a source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    pub path: DocumentPath,
    pub is_folder: bool,
    /// Bytes. `0` for a folder.
    pub size: u64,
    pub modified: Option<SystemTime>,
    /// Differs whenever the content does. It may also change while the content stays the same:
    /// Nextcloud gives a file a new one when it is locked.
    pub revision: String,
    /// What the source says about this person. A save can still be refused.
    pub can_write: bool,
    /// Kept on storage that others change without the source noticing at once, so its locks do not
    /// protect the file.
    pub is_external: bool,
}

impl Entry {
    /// `None` for folders and files no editor opens.
    pub fn kind(&self) -> Option<DocumentKind> {
        if self.is_folder {
            None
        } else {
            DocumentKind::of(self.path.name())
        }
    }
}
