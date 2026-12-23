use std::time::{Duration, SystemTime};

use uuid::Uuid;

use crate::domains::library::{DocumentPath, Entry, SourceId};

/// The editor and the sources give up a lock that is not refreshed for this long.
const LOCK_TIME: Duration = Duration::from_secs(30 * 60);

/// A document that is open in the editor.
///
/// Its id is the file id the editor sees. A file has at most one that is not closed, so everyone
/// who may edit a folder of the server works on the same document.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Edit {
    pub id: Uuid,
    /// Whose file it is. `None` in a folder that several people share.
    pub owner: Option<Uuid>,
    /// Who opened or saved it last. Unsaved changes are delivered with their rights.
    pub user_id: Uuid,
    pub source: SourceId,
    pub path: DocumentPath,
    /// Grows whenever the content does not match what the editor may have kept.
    pub version: i64,
    /// The revision `version` stands for, until the editor has loaded the content.
    pub seen_revision: String,
    /// What the editor works on.
    pub base: Option<Base>,
    pub source_lock: Option<SourceLock>,
    pub editor_lock: Option<EditorLock>,
    pub unsaved: Option<Unsaved>,
    /// Set when changes went to a copy instead of the file.
    pub saved_as: Option<(SourceId, DocumentPath)>,
    /// When the file last got changes from the editor.
    pub saved_at: Option<SystemTime>,
    pub touched_at: SystemTime,
    pub closed_at: Option<SystemTime>,
}

/// The content the editor loaded or saved last. A save may only replace this.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Base {
    pub revision: String,
    pub sha256: Vec<u8>,
    pub size: u64,
}

/// A lock Inkspace holds on the file where it lives.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceLock {
    pub token: String,
    pub expires_at: SystemTime,
}

/// The lock the editor holds on the document while someone has it open. It stays here after it ran
/// out or was given back, because it names the window that knows [`Edit::base`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorLock {
    pub id: String,
    pub expires_at: SystemTime,
}

/// Content on the disk of the service.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Spooled {
    pub id: Uuid,
    pub size: u64,
    pub sha256: Vec<u8>,
}

/// Changes that have not reached the file yet.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Unsaved {
    pub content: Spooled,
    pub reason: UnsavedReason,
    pub since: SystemTime,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnsavedReason {
    /// The source does not answer. Inkspace keeps trying.
    Unavailable,
    /// The file was changed elsewhere.
    Changed,
    /// The file was deleted or moved.
    Missing,
    /// Someone else holds a lock on the file.
    Locked,
    /// The source does not accept the file, for example because it is full.
    Refused,
}

impl Edit {
    pub fn new(owner: Option<Uuid>, user_id: Uuid, source: SourceId, entry: &Entry) -> Self {
        Self {
            id: Uuid::new_v4(),
            owner,
            user_id,
            source,
            path: entry.path.clone(),
            version: 1,
            seen_revision: entry.revision.clone(),
            base: None,
            source_lock: None,
            editor_lock: None,
            unsaved: None,
            saved_as: None,
            saved_at: None,
            touched_at: SystemTime::now(),
            closed_at: None,
        }
    }

    /// Whether someone has the document open in the editor.
    pub fn is_live(&self) -> bool {
        self.live_lock().is_some()
    }

    /// The id of the editor's lock, unless it has run out.
    pub fn live_lock(&self) -> Option<&str> {
        self.editor_lock
            .as_ref()
            .filter(|lock| lock.expires_at > SystemTime::now())
            .map(|lock| lock.id.as_str())
    }

    pub fn set_editor_lock(&mut self, id: String) {
        self.editor_lock = Some(EditorLock {
            id,
            expires_at: SystemTime::now() + LOCK_TIME,
        });
    }

    /// Ends the lock. The editor may still send its last save.
    pub fn end_editor_lock(&mut self) {
        if let Some(lock) = &mut self.editor_lock {
            lock.expires_at = SystemTime::now();
        }
    }

    /// Records what a window loaded, unless the editor already works on something.
    pub fn loaded(&mut self, base: Base) {
        if self.is_live() && self.base.is_some() {
            return;
        }
        let is_known = self
            .base
            .as_ref()
            .is_some_and(|known| known.sha256 == base.sha256);
        if !self.is_live() && !is_known {
            // The window that had the lock has not seen this.
            self.editor_lock = None;
        }
        self.base = Some(base);
    }

    /// Whether [`Edit::base`] is what the window with this lock works on.
    pub fn is_base_of(&self, lock: &str) -> bool {
        self.editor_lock
            .as_ref()
            .is_some_and(|last| last.id == lock)
    }

    pub fn set_source_lock(&mut self, token: String) {
        self.source_lock = Some(SourceLock {
            token,
            expires_at: SystemTime::now() + LOCK_TIME,
        });
    }

    /// Takes over what the source has now, unless the editor already works on something.
    pub fn follow(&mut self, entry: &Entry) {
        if self.is_live() && self.base.is_some() || self.unsaved.is_some() {
            return;
        }
        if self
            .base
            .as_ref()
            .is_some_and(|base| base.revision != entry.revision)
        {
            self.base = None;
        }
        if self.seen_revision != entry.revision {
            self.seen_revision.clone_from(&entry.revision);
            self.version += 1;
        }
    }

    /// Records that the file now holds `content`.
    pub fn saved(&mut self, entry: &Entry, content: &Spooled) {
        self.seen_revision.clone_from(&entry.revision);
        self.base = Some(Base {
            revision: entry.revision.clone(),
            sha256: content.sha256.clone(),
            size: content.size,
        });
        self.unsaved = None;
        self.saved_at = Some(SystemTime::now());
    }

    pub fn touch(&mut self) {
        self.touched_at = SystemTime::now();
    }

    pub fn is_idle(&self, time: Duration) -> bool {
        !self.is_live() && self.touched_at + time <= SystemTime::now()
    }
}
