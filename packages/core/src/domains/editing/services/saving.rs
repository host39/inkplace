//! Brings changes from the disk of the service to the file.

use futures_util::StreamExt;
use jiff::Timestamp;
use sha2::{Digest, Sha256};

use crate::domains::editing::entities::{Base, Edit, Spooled, UnsavedReason, conflict_copy};
use crate::domains::editing::services::EditService;
use crate::domains::library::error::{
    CHANGED, EXISTS, LOCKED, changed, exists, locked, unavailable,
};
use crate::domains::library::{DocumentPath, Entry, Locking, Replace, Source, SourceId};
use crate::ports::accounts::Caller;
use crate::shared::errors::{DomainError, DomainResult};

/// A lock can run out, and taking a new one can change the revision.
const ATTEMPTS: usize = 3;

impl EditService {
    /// Tries to save the changes that wait. Afterwards they are saved, or `edit` says why not.
    pub(super) async fn deliver(&self, caller: &Caller, edit: &mut Edit) -> DomainResult<()> {
        let Some(content) = edit.unsaved.as_ref().map(|unsaved| unsaved.content.clone()) else {
            return Ok(());
        };
        let written = match self.catalog.find(caller, &edit.source).await {
            Ok(source) => self.replace_base(source.as_ref(), edit, &content).await,
            // The connection or folder is gone.
            Err(DomainError::EntityNotFound { .. }) => {
                Err(DomainError::forbidden("The source is gone."))
            }
            Err(error) => Err(error),
        };
        match written {
            Ok(entry) => edit.saved(&entry, &content),
            Err(error) => {
                tracing::warn!(edit = %edit.id, error = %error, "editing.save.failed");
                if let Some(unsaved) = &mut edit.unsaved {
                    unsaved.reason = reason(&error);
                }
            }
        }
        Ok(())
    }

    /// Writes `content` if the file still holds what the editor loaded.
    async fn replace_base(
        &self,
        source: &dyn Source,
        edit: &mut Edit,
        content: &Spooled,
    ) -> DomainResult<Entry> {
        let Some(base) = edit.base.clone() else {
            return Err(changed(&edit.path));
        };
        let mut revision = base.revision.clone();
        let mut attempt = 1;
        loop {
            let lock = edit.source_lock.as_ref().map(|lock| lock.token.clone());
            let written = source
                .write(
                    &edit.path,
                    self.spool.open(content.id).await?,
                    content.size,
                    Replace::Revision(revision.clone()),
                    lock.as_deref(),
                )
                .await;
            let error = match written {
                Err(error) if attempt < ATTEMPTS => error,
                result => return result,
            };
            match error.code() {
                // A new revision does not always mean new content, and sources that forgot the
                // lock, for example in a restart, refuse its token the same way.
                CHANGED => {
                    if edit.source_lock.is_some()
                        && let Locking::HeldByOther(_) = self.hold(source, edit).await?
                    {
                        return Err(locked(&edit.path));
                    }
                    let (entry, current) = read_base(source, &edit.path).await?;
                    if current.sha256 == content.sha256 {
                        return Ok(entry);
                    }
                    if current.sha256 != base.sha256 {
                        return Err(error);
                    }
                    revision = current.revision;
                }
                LOCKED if matches!(self.hold(source, edit).await?, Locking::Locked(_)) => {}
                _ => return Err(error),
            }
            attempt += 1;
        }
    }

    /// Replaces what the file holds now, whatever that is.
    pub(super) async fn overwrite(&self, caller: &Caller, edit: &mut Edit) -> DomainResult<()> {
        let source = self.catalog.find(caller, &edit.source).await?;
        match read_base(source.as_ref(), &edit.path).await {
            Ok((_, base)) => {
                edit.base = Some(base);
                self.deliver(caller, edit).await
            }
            Err(DomainError::EntityNotFound { .. }) => {
                let Some(unsaved) = edit.unsaved.clone() else {
                    return Ok(());
                };
                let content = self.spool.open(unsaved.content.id).await?;
                let entry = source
                    .write(
                        &edit.path,
                        content,
                        unsaved.content.size,
                        Replace::Never,
                        None,
                    )
                    .await?;
                edit.source_lock = None;
                edit.saved(&entry, &unsaved.content);
                Ok(())
            }
            Err(error) => Err(error),
        }
    }

    /// Puts the changes in a copy next to the file, or in Inkspace Storage when that is not possible. An
    /// open editor goes on with the copy.
    pub(super) async fn keep_copy(&self, caller: &Caller, edit: &mut Edit) -> DomainResult<()> {
        let Some(unsaved) = edit.unsaved.clone() else {
            return Ok(());
        };
        let beside = self
            .write_copy(caller, &edit.source, &edit.path, &unsaved.content)
            .await;
        let (source, entry) = match beside {
            Ok(entry) => (edit.source.clone(), entry),
            Err(error) => {
                tracing::warn!(edit = %edit.id, error = %error, "editing.copy.failed");
                let name = DocumentPath::parse(edit.path.name())?;
                let mine = SourceId::my_files();
                let entry = self
                    .write_copy(caller, &mine, &name, &unsaved.content)
                    .await?;
                (mine, entry)
            }
        };
        edit.saved_as = Some((source.clone(), entry.path.clone()));
        if !edit.is_live() {
            edit.unsaved = None;
            self.close(caller, edit).await;
            return Ok(());
        }
        if let Ok(original) = self.catalog.find(caller, &edit.source).await {
            self.release(original.as_ref(), edit).await;
        }
        edit.source_lock = None;
        if source == SourceId::my_files() {
            edit.owner = Some(caller.user_id);
        }
        edit.source = source;
        edit.path = entry.path.clone();
        edit.saved(&entry, &unsaved.content);
        Ok(())
    }

    async fn write_copy(
        &self,
        caller: &Caller,
        source: &SourceId,
        path: &DocumentPath,
        content: &Spooled,
    ) -> DomainResult<Entry> {
        let source = self.catalog.find(caller, source).await?;
        let mut at = Timestamp::now();
        for _ in 1..ATTEMPTS {
            let target = conflict_copy(path, at)?;
            let bytes = self.spool.open(content.id).await?;
            match source
                .write(&target, bytes, content.size, Replace::Never, None)
                .await
            {
                Err(error) if error.code() == EXISTS => at += jiff::SignedDuration::from_secs(1),
                result => return result,
            }
        }
        Err(exists(path))
    }
}

/// What the file holds now.
async fn read_base(source: &dyn Source, path: &DocumentPath) -> DomainResult<(Entry, Base)> {
    let mut file = source.read(path).await?;
    let mut hasher = Sha256::new();
    let mut size = 0;
    while let Some(chunk) = file.content.next().await {
        let chunk = chunk.map_err(|_| unavailable(&source.info().name))?;
        size += chunk.len() as u64;
        hasher.update(&chunk);
    }
    let base = Base {
        revision: file.entry.revision.clone(),
        sha256: hasher.finalize().to_vec(),
        size,
    };
    Ok((file.entry, base))
}

fn reason(error: &DomainError) -> UnsavedReason {
    match error {
        DomainError::EntityNotFound { .. } => UnsavedReason::Missing,
        DomainError::Unavailable { .. } | DomainError::Internal { .. } => {
            UnsavedReason::Unavailable
        }
        _ => match error.code() {
            CHANGED => UnsavedReason::Changed,
            LOCKED => UnsavedReason::Locked,
            _ => UnsavedReason::Refused,
        },
    }
}
