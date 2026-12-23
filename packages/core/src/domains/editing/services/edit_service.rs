use std::sync::Arc;
use std::time::{Duration, SystemTime};

use base64::Engine;
use base64::prelude::BASE64_URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use tokio::sync::OwnedMutexGuard;
use uuid::Uuid;

use crate::domains::editing::entities::{
    Access, Edit, EditGrant, Unsaved, UnsavedReason, ViewReason,
};
use crate::domains::editing::repositories::{
    EditRepository, Editor, EditorAction, EditorInfo, SpoolStore,
};
use crate::domains::library::error::LOCKED;
use crate::domains::library::{
    DocumentKind, DocumentPath, Entry, Locking, Opened, OpenedRepository, Source, SourceCatalog,
    SourceId, SourceKind, extension,
};
use crate::ports::accounts::{Accounts, Caller};
use crate::ports::encryption::Encryption;
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::keyed_locks::KeyedLocks;

/// How long an editor window can load and save. The WOPI rules advise ten hours.
const GRANT_TIME: Duration = Duration::from_secs(10 * 60 * 60);
/// How long a document stays open here after the last window closed. The editor sends its last
/// save a moment later, and a person may still decide about a conflict.
const IDLE_TIME: Duration = Duration::from_secs(5 * 60);
/// How long to wait for a source that does not answer before the changes go to Inkspace Storage.
const PATIENCE: Duration = Duration::from_secs(24 * 60 * 60);
/// How long a person can look up where the changes of a closed document went.
const HISTORY: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// A document that was opened for one editor window.
#[derive(Debug)]
pub struct OpenEdit {
    pub edit: Edit,
    /// The page of the editor. It expects `token` in a form post.
    pub url: String,
    pub token: String,
    pub expires_at: SystemTime,
    pub access: Access,
}

/// What to do with changes that cannot replace the file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConflictChoice {
    /// Replace what the file holds now.
    Overwrite,
    /// Keep both: put the changes in a copy next to the file.
    Copy,
    /// Drop the changes.
    Discard,
}

/// Opens documents in the editor and brings their changes back to the file they came from.
///
/// A save never replaces content the editor has not seen. What cannot be saved stays on the disk of
/// the service until it can, or until it is in a copy.
pub struct EditService {
    pub(super) repository: Arc<dyn EditRepository>,
    pub(super) catalog: Arc<SourceCatalog>,
    pub(super) spool: Arc<dyn SpoolStore>,
    pub(super) accounts: Arc<dyn Accounts>,
    opened: Arc<dyn OpenedRepository>,
    encryption: Arc<dyn Encryption>,
    editor: Option<Arc<dyn Editor>>,
    /// Requests about one document wait for each other.
    turns: KeyedLocks<Uuid>,
    opening: KeyedLocks<(SourceId, DocumentPath)>,
}

impl EditService {
    pub fn new(
        repository: Arc<dyn EditRepository>,
        catalog: Arc<SourceCatalog>,
        opened: Arc<dyn OpenedRepository>,
        accounts: Arc<dyn Accounts>,
        encryption: Arc<dyn Encryption>,
        spool: Arc<dyn SpoolStore>,
        editor: Option<Arc<dyn Editor>>,
    ) -> Self {
        Self {
            repository,
            catalog,
            spool,
            accounts,
            opened,
            encryption,
            editor,
            turns: KeyedLocks::default(),
            opening: KeyedLocks::default(),
        }
    }

    /// The document server and the types of files it opens. `None` when no editor is set up.
    pub async fn editor(&self) -> Option<DomainResult<EditorInfo>> {
        match &self.editor {
            Some(editor) => Some(editor.check().await),
            None => None,
        }
    }

    pub async fn open(
        &self,
        caller: &Caller,
        source_id: &SourceId,
        path: &DocumentPath,
    ) -> DomainResult<OpenEdit> {
        let editor = self.editor.as_ref().ok_or_else(|| {
            DomainError::unavailable("No editor is set up on this server.", "EDITOR_NOT_SET_UP")
        })?;
        let source = self.catalog.find(caller, source_id).await?;
        if source.info().kind == SourceKind::MyFiles {
            self.encryption.admit(caller.user_id, None).await?;
        }
        let entry = source.stat(path).await?;
        if entry.kind().is_none() {
            return Err(not_supported());
        }

        let _opening = self.opening.lock((source_id.clone(), path.clone())).await;
        let owner = (source.info().kind != SourceKind::Folder).then_some(caller.user_id);
        let known = self.repository.find_open(owner, source_id, path).await?;
        let mut edit =
            known.unwrap_or_else(|| Edit::new(owner, caller.user_id, source_id.clone(), &entry));
        let _turn = self.turns.lock(edit.id).await;
        // Someone may have worked on it, or closed it, while this waited.
        match self.repository.find(edit.id).await? {
            Some(current) if current.closed_at.is_none() => edit = current,
            Some(_) => edit = Edit::new(owner, caller.user_id, source_id.clone(), &entry),
            None => {}
        }

        let pages = editor
            .action(&extension(path.name()).unwrap_or_default(), edit.id)
            .await?;
        let access = self
            .access(source.as_ref(), &mut edit, &entry, &pages)
            .await?;
        // Locking gives a file on Nextcloud a new revision.
        edit.follow(&source.stat(path).await?);
        edit.touch();
        let can_write = matches!(access, Access::Edit { .. });
        if can_write {
            edit.user_id = caller.user_id;
        }
        self.repository.save(&edit).await?;

        let url = if can_write { pages.edit } else { pages.view };
        let expires_at = SystemTime::now() + GRANT_TIME;
        let token = new_token()?;
        let grant = EditGrant {
            edit_id: edit.id,
            user_id: caller.user_id,
            can_write,
            expires_at,
        };
        self.repository.insert_grant(&hash(&token), &grant).await?;
        let opened = Opened {
            source: source_id.clone(),
            path: path.clone(),
            at: SystemTime::now(),
        };
        self.opened.record(caller.user_id, &opened).await?;
        Ok(OpenEdit {
            edit,
            url: url.ok_or_else(not_supported)?,
            token,
            expires_at,
            access,
        })
    }

    async fn access(
        &self,
        source: &dyn Source,
        edit: &mut Edit,
        entry: &Entry,
        pages: &EditorAction,
    ) -> DomainResult<Access> {
        if !source.info().is_writable || !entry.can_write {
            return Ok(Access::View(ViewReason::NoPermission));
        }
        if pages.edit.is_none() {
            return Ok(Access::View(ViewReason::Format));
        }
        Ok(match self.hold(source, edit).await? {
            Locking::Locked(_) => Access::Edit {
                is_protected: !entry.is_external,
            },
            // Only Inkspace writes there.
            Locking::Unsupported => Access::Edit {
                is_protected: source.info().kind == SourceKind::MyFiles,
            },
            Locking::HeldByOther(name) => Access::View(ViewReason::LockedBy(name)),
        })
    }

    /// Keeps or takes the lock on the file where it lives.
    pub(super) async fn hold(&self, source: &dyn Source, edit: &mut Edit) -> DomainResult<Locking> {
        if let Some(lock) = edit.source_lock.take()
            && lock.expires_at > SystemTime::now()
        {
            match source.refresh_lock(&edit.path, &lock.token).await {
                Ok(()) => {
                    edit.set_source_lock(lock.token.clone());
                    return Ok(Locking::Locked(lock.token));
                }
                // The source has dropped the lock.
                Err(error) if error.code() == LOCKED => {}
                Err(error) => {
                    edit.source_lock = Some(lock);
                    return Err(error);
                }
            }
        }
        let locking = source.lock(&edit.path).await?;
        if let Locking::Locked(token) = &locking {
            edit.set_source_lock(token.clone());
        }
        Ok(locking)
    }

    /// Gives the lock on the file back. A lock that stays behind runs out on its own.
    pub(super) async fn release(&self, source: &dyn Source, edit: &mut Edit) {
        if let Some(lock) = edit.source_lock.take()
            && let Err(error) = source.unlock(&edit.path, &lock.token).await
        {
            tracing::warn!(edit = %edit.id, error = %error, "editing.unlock.failed");
        }
    }

    /// The state of a document of this person, or of one in a folder they share with others.
    pub async fn get(&self, caller: &Caller, id: Uuid) -> DomainResult<Edit> {
        let missing = || DomainError::not_found("Edit", id);
        let edit = self.repository.find(id).await?.ok_or_else(missing)?;
        let may_see = match edit.owner {
            Some(owner) => owner == caller.user_id,
            None => self.catalog.find(caller, &edit.source).await.is_ok(),
        };
        may_see.then_some(edit).ok_or_else(missing)
    }

    /// Documents whose changes did not simply reach the file: they wait, or went to a copy.
    pub async fn list_unsaved(&self, caller: &Caller) -> DomainResult<Vec<Edit>> {
        let mut edits = self.repository.list_by_user(caller.user_id).await?;
        edits.retain(|edit| edit.unsaved.is_some() || edit.saved_as.is_some());
        Ok(edits)
    }

    /// Decides what happens to changes that could not be saved.
    pub async fn resolve(
        &self,
        caller: &Caller,
        id: Uuid,
        choice: ConflictChoice,
    ) -> DomainResult<Edit> {
        self.get(caller, id).await?;
        let (_turn, mut edit) = self.take(id).await?;
        let Some(unsaved) = edit.unsaved.clone() else {
            return Err(DomainError::business_rule(
                "This document has no unsaved changes.",
                "NOTHING_UNSAVED",
            ));
        };
        match choice {
            ConflictChoice::Overwrite => {
                self.overwrite(caller, &mut edit).await?;
            }
            ConflictChoice::Copy => self.keep_copy(caller, &mut edit).await?,
            ConflictChoice::Discard => {
                edit.unsaved = None;
                self.close(caller, &mut edit).await;
            }
        }
        edit.touch();
        self.store(&edit, Some(&unsaved)).await?;
        Ok(edit)
    }

    /// Disconnects an account, unless changes on their way to it would be lost.
    pub async fn disconnect(&self, caller: &Caller, connection: Uuid) -> DomainResult<()> {
        let source = SourceId::connection(connection);
        for open in self.repository.list_open().await? {
            if open.source != source || open.owner != Some(caller.user_id) {
                continue;
            }
            if !self.finish(caller, open.id).await? {
                return Err(DomainError::business_rule(
                    "A document from this account is still open or has unsaved changes. Close it \
                     first.",
                    "CONNECTION_IN_USE",
                ));
            }
        }
        self.catalog
            .connections()
            .disconnect(caller, connection)
            .await?;
        self.opened.forget(caller.user_id, &source, None).await
    }

    /// Makes sure that no editor window still works on a file of this person that is about to go.
    pub async fn settle(
        &self,
        caller: &Caller,
        source: &SourceId,
        path: &DocumentPath,
    ) -> DomainResult<()> {
        let owner = Some(caller.user_id);
        let open = self.repository.find_open(owner, source, path).await?;
        if let Some(edit) = open
            && !self.finish(caller, edit.id).await?
        {
            return Err(DomainError::business_rule(
                format!("'{path}' is still open or has unsaved changes. Close it first."),
                "DOCUMENT_IN_USE",
            ));
        }
        self.opened.forget(caller.user_id, source, Some(path)).await
    }

    /// Closes the edit unless a window or changes that wait still need it.
    async fn finish(&self, caller: &Caller, id: Uuid) -> DomainResult<bool> {
        let Ok((_turn, mut edit)) = self.take(id).await else {
            return Ok(true);
        };
        if edit.is_live() || edit.unsaved.is_some() {
            return Ok(false);
        }
        self.close(caller, &mut edit).await;
        self.store(&edit, None).await?;
        Ok(true)
    }

    /// Delivers changes that wait, and closes documents nobody has open. Run it every minute.
    pub async fn sweep(&self) -> DomainResult<()> {
        for edit in self.repository.list_open().await? {
            if let Err(error) = self.tend(edit.id).await {
                tracing::error!(edit = %edit.id, error = %error, "editing.sweep.failed");
            }
        }
        self.repository.purge(SystemTime::now() - HISTORY).await?;
        let open = self.repository.list_open().await?;
        let keep: Vec<_> = open
            .into_iter()
            .filter_map(|edit| edit.unsaved.map(|unsaved| unsaved.content.id))
            .collect();
        self.spool.prune(&keep).await
    }

    async fn tend(&self, id: Uuid) -> DomainResult<()> {
        let (_turn, mut edit) = self.take(id).await?;
        let Some(account) = self.accounts.find(edit.user_id).await? else {
            return Ok(());
        };
        let before = edit.clone();
        let retry = |unsaved: &Unsaved| {
            matches!(
                unsaved.reason,
                UnsavedReason::Unavailable | UnsavedReason::Locked
            )
        };
        if edit.unsaved.as_ref().is_some_and(retry) {
            self.deliver(&account.caller, &mut edit).await?;
        }
        if edit.is_idle(IDLE_TIME) {
            match &edit.unsaved {
                None => self.close(&account.caller, &mut edit).await,
                Some(unsaved)
                    if unsaved.reason == UnsavedReason::Unavailable
                        && unsaved.since + PATIENCE > SystemTime::now() => {}
                Some(_) => self.keep_copy(&account.caller, &mut edit).await?,
            }
        }
        if edit != before {
            self.store(&edit, before.unsaved.as_ref()).await?;
        }
        Ok(())
    }

    /// Ends the edit. The editor cannot load or save it any more.
    pub(super) async fn close(&self, caller: &Caller, edit: &mut Edit) {
        match self.catalog.find(caller, &edit.source).await {
            Ok(source) => self.release(source.as_ref(), edit).await,
            Err(_) => edit.source_lock = None,
        }
        edit.closed_at = Some(SystemTime::now());
    }

    /// The edit, for as long as the guard lives. Fails when it is closed.
    pub(super) async fn take(&self, id: Uuid) -> DomainResult<(OwnedMutexGuard<()>, Edit)> {
        let turn = self.turns.lock(id).await;
        let edit = self.repository.find(id).await?;
        edit.filter(|edit| edit.closed_at.is_none())
            .map(|edit| (turn, edit))
            .ok_or_else(|| DomainError::not_found("Edit", id))
    }

    /// Saves the edit, then deletes the content it had before when nothing needs it any more.
    pub(super) async fn store(&self, edit: &Edit, before: Option<&Unsaved>) -> DomainResult<()> {
        self.repository.save(edit).await?;
        if let Some(before) = before
            && edit.unsaved.as_ref().map(|unsaved| unsaved.content.id) != Some(before.content.id)
        {
            self.spool.remove(before.content.id).await?;
        }
        Ok(())
    }

    /// Whose editor window a token belongs to. `None` when the token no longer works.
    pub async fn authorize(
        &self,
        token: &str,
        edit_id: Uuid,
    ) -> DomainResult<Option<(Caller, EditGrant)>> {
        let grant = self.repository.find_grant(&hash(token)).await?;
        let Some(grant) =
            grant.filter(|grant| grant.edit_id == edit_id && grant.expires_at > SystemTime::now())
        else {
            return Ok(None);
        };
        let account = self.accounts.find(grant.user_id).await?;
        Ok(account
            .filter(|account| account.is_active)
            .map(|account| (account.caller, grant)))
    }
}

fn new_token() -> DomainResult<String> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes)
        .map_err(|error| DomainError::internal("editing.token.random", error))?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(bytes))
}

fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token).to_vec()
}

fn not_supported() -> DomainError {
    DomainError::business_rule(
        format!(
            "The editor opens these files: {}.",
            DocumentKind::ALL
                .iter()
                .flat_map(|kind| kind.extensions())
                .copied()
                .collect::<Vec<_>>()
                .join(", ")
        ),
        "NOT_A_DOCUMENT",
    )
}
