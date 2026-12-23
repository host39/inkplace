use std::time::SystemTime;

use crate::domains::library::entities::{DocumentPath, SourceId};

/// When a person last opened or added a document through Inkspace.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Opened {
    pub source: SourceId,
    pub path: DocumentPath,
    pub at: SystemTime,
}
