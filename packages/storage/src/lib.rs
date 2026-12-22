//! Documents on the local disk. Every path is opened relative to the folder of its source, so
//! neither `..` nor a link can lead out of it.

mod disk;
mod folder_source;
mod local_files;
mod spool;

pub use crate::folder_source::FolderSource;
pub use crate::local_files::{Folder, LocalStore};
pub use crate::spool::DiskSpool;
