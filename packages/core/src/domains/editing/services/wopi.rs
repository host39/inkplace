//! What the editor asks for while a document is open: the operations of a WOPI host.

use std::time::SystemTime;

use sha2::{Digest, Sha256};

use crate::domains::editing::entities::{Base, Edit, EditGrant, Spooled, Unsaved, UnsavedReason};
use crate::domains::editing::services::EditService;
use crate::domains::library::{ByteStream, Source};
use crate::ports::accounts::Caller;
use crate::shared::errors::{DomainError, DomainResult};

/// What the editor needs to know about a document before it loads it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FileInfo {
    pub name: String,
    pub size: u64,
    pub version: i64,
    pub can_write: bool,
    /// Where the document lives, for people to read.
    pub source_name: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockRequest {
    Get,
    Lock(String),
    Refresh(String),
    Unlock(String),
    /// Trades the lock `old` for `new`.
    Relock {
        old: String,
        new: String,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LockResult {
    /// The lock that is held now, empty for none.
    Done { lock: String, version: i64 },
    /// Another lock is held, empty for none.
    Mismatch(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PutResult {
    Saved {
        version: i64,
    },
    /// Another lock is held, empty for none.
    Mismatch(String),
    /// The file cannot take the changes. They are kept until the person decides.
    Conflict(UnsavedReason),
    /// The source does not answer. The changes are kept, and saved when it does.
    Waiting,
}

impl EditService {
    pub async fn file_info(&self, caller: &Caller, grant: &EditGrant) -> DomainResult<FileInfo> {
        let (_turn, mut edit) = self.take(grant.edit_id).await?;
        let source = self.catalog.find(caller, &edit.source).await?;
        let size = if let Some(unsaved) = &edit.unsaved {
            unsaved.content.size
        } else {
            let entry = source.stat(&edit.path).await?;
            edit.follow(&entry);
            edit.base.as_ref().map_or(entry.size, |base| base.size)
        };
        edit.touch();
        self.store(&edit, None).await?;
        Ok(FileInfo {
            name: edit.path.name().to_owned(),
            size,
            version: edit.version,
            can_write: grant.can_write,
            source_name: source.info().name.clone(),
        })
    }

    /// The content the editor loads: what is in the file, or changes that are not there yet.
    pub async fn contents(
        &self,
        caller: &Caller,
        grant: &EditGrant,
    ) -> DomainResult<(u64, ByteStream)> {
        let (_turn, mut edit) = self.take(grant.edit_id).await?;
        let source = self.catalog.find(caller, &edit.source).await?;
        if let Some(unsaved) = &edit.unsaved {
            let content = self.spool.open(unsaved.content.id).await?;
            return Ok((unsaved.content.size, content));
        }
        // Stored first, so the recorded hash is the one of the bytes the editor gets.
        let file = source.read(&edit.path).await?;
        let copy = self.spool.receive(file.content).await?;
        let content = self.spool.open(copy.id).await;
        self.spool.remove(copy.id).await?;
        edit.loaded(Base {
            revision: file.entry.revision,
            sha256: copy.sha256,
            size: copy.size,
        });
        edit.touch();
        self.store(&edit, None).await?;
        Ok((copy.size, content?))
    }

    pub async fn lock(
        &self,
        caller: &Caller,
        grant: &EditGrant,
        request: LockRequest,
    ) -> DomainResult<LockResult> {
        let (_turn, mut edit) = self.take(grant.edit_id).await?;
        let held = edit.live_lock().map(str::to_owned);
        if request == LockRequest::Get {
            return Ok(LockResult::Done {
                lock: held.unwrap_or_default(),
                version: edit.version,
            });
        }
        writable(grant)?;
        let (fits, next) = match request {
            LockRequest::Get => (true, held.clone()),
            LockRequest::Lock(id) => (held.as_ref().is_none_or(|held| *held == id), Some(id)),
            LockRequest::Refresh(id) => (held.as_ref() == Some(&id), Some(id)),
            LockRequest::Unlock(id) => (held.as_ref() == Some(&id), None),
            LockRequest::Relock { old, new } => (held.as_ref() == Some(&old), Some(new)),
        };
        if !fits {
            return Ok(LockResult::Mismatch(held.unwrap_or_default()));
        }

        let source = self.catalog.find(caller, &edit.source).await?;
        let lock = next.clone().unwrap_or_default();
        if let Some(id) = next {
            if held.is_none() && edit.unsaved.is_none() {
                // A new session loads the content again.
                edit.base = None;
            }
            edit.set_editor_lock(id);
            // Saving takes the lock again when this did not work.
            if let Err(error) = self.hold(source.as_ref(), &mut edit).await {
                tracing::warn!(edit = %edit.id, error = %error, "editing.lock.failed");
            }
        } else {
            edit.end_editor_lock();
            if edit.unsaved.is_none() {
                self.release(source.as_ref(), &mut edit).await;
            }
        }
        edit.touch();
        self.store(&edit, None).await?;
        Ok(LockResult::Done {
            lock,
            version: edit.version,
        })
    }

    /// Takes changes from the editor. They are on the disk of the service before anything else
    /// happens, so no failure loses them.
    pub async fn put(
        &self,
        caller: &Caller,
        grant: &EditGrant,
        lock: Option<&str>,
        content: ByteStream,
    ) -> DomainResult<PutResult> {
        writable(grant)?;
        let content = self.spool.receive(content).await?;
        let id = content.id;
        let result = self.put_spooled(caller, grant, lock, content).await;
        let kept = match &result {
            Ok(PutResult::Mismatch(_)) => false,
            Ok(_) => true,
            Err(_) => self
                .repository
                .find(grant.edit_id)
                .await?
                .and_then(|edit| edit.unsaved)
                .is_some_and(|unsaved| unsaved.content.id == id),
        };
        if !kept {
            self.spool.remove(id).await?;
        }
        result
    }

    async fn put_spooled(
        &self,
        caller: &Caller,
        grant: &EditGrant,
        lock: Option<&str>,
        content: Spooled,
    ) -> DomainResult<PutResult> {
        let (_turn, mut edit) = self.take(grant.edit_id).await?;
        let held = edit.live_lock().map(str::to_owned);
        match (&held, lock) {
            (Some(held), given) if given != Some(held) => {
                return Ok(PutResult::Mismatch(held.clone()));
            }
            // The editor may fill a new, empty file without a lock.
            (None, None) => {
                let source = self.catalog.find(caller, &edit.source).await?;
                if !self.is_empty(source.as_ref(), &mut edit).await? {
                    return Ok(PutResult::Mismatch(String::new()));
                }
            }
            // With a lock that ran out, the save still counts. Another window may have loaded
            // something newer since, and this save must not replace that.
            (None, Some(given)) if !edit.is_base_of(given) => edit.base = None,
            _ => {}
        }

        edit.user_id = caller.user_id;
        edit.touch();
        let is_same = edit
            .base
            .as_ref()
            .is_some_and(|base| base.sha256 == content.sha256);
        let before = edit.unsaved.take();
        if is_same {
            // Nothing changed, or everything was undone. Sources need no new version for that.
            self.store(&edit, before.as_ref()).await?;
            self.spool.remove(content.id).await?;
            return Ok(PutResult::Saved {
                version: edit.version,
            });
        }
        edit.version += 1;
        edit.unsaved = Some(Unsaved {
            content,
            reason: before
                .as_ref()
                .map_or(UnsavedReason::Unavailable, |before| before.reason),
            since: before
                .as_ref()
                .map_or_else(SystemTime::now, |before| before.since),
        });
        self.store(&edit, before.as_ref()).await?;

        let waiting = edit.unsaved.clone();
        self.deliver(caller, &mut edit).await?;
        self.store(&edit, waiting.as_ref()).await?;
        Ok(match &edit.unsaved {
            None => PutResult::Saved {
                version: edit.version,
            },
            Some(unsaved) if unsaved.reason == UnsavedReason::Unavailable => PutResult::Waiting,
            Some(unsaved) => PutResult::Conflict(unsaved.reason),
        })
    }

    /// Whether the document is a new file without content. Then that is what a save replaces.
    async fn is_empty(&self, source: &dyn Source, edit: &mut Edit) -> DomainResult<bool> {
        let entry = source.stat(&edit.path).await?;
        if entry.size > 0 || edit.unsaved.is_some() {
            return Ok(false);
        }
        edit.base = Some(Base {
            revision: entry.revision,
            sha256: Sha256::digest([]).to_vec(),
            size: 0,
        });
        Ok(true)
    }
}

fn writable(grant: &EditGrant) -> DomainResult<()> {
    if grant.can_write {
        Ok(())
    } else {
        Err(DomainError::forbidden("This document is open read only."))
    }
}
