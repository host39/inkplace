use std::sync::Arc;

use uuid::Uuid;

use crate::domains::editing::{EditService, SpoolStore};
use crate::domains::encrypted::entities::{EncryptedFile, SealedRecord};
use crate::domains::encrypted::repositories::EncryptedFileRepository;
use crate::domains::library::error::CHANGED;
use crate::domains::library::{
    ByteStream, DocumentPath, Entry, Replace, SourceCatalog, SourceId, check_document,
};
use crate::ports::accounts::Caller;
use crate::ports::encryption::Encryption;
use crate::shared::errors::{DomainError, DomainResult};

/// Room for the longest path, sealed and padded.
const MAX_SEALED_LENGTH: usize = 16 * 1024;

/// Stores what browsers sealed, and moves files between plain and encrypted when a person turns
/// encryption on or off.
///
/// A file always points to content that was stored completely before, so an interruption leaves the
/// earlier version or the new one, never a mix.
pub struct EncryptedFileService {
    repository: Arc<dyn EncryptedFileRepository>,
    contents: Arc<dyn SpoolStore>,
    encryption: Arc<dyn Encryption>,
    catalog: Arc<SourceCatalog>,
    edits: Arc<EditService>,
}

impl EncryptedFileService {
    pub fn new(
        repository: Arc<dyn EncryptedFileRepository>,
        contents: Arc<dyn SpoolStore>,
        encryption: Arc<dyn Encryption>,
        catalog: Arc<SourceCatalog>,
        edits: Arc<EditService>,
    ) -> Self {
        Self {
            repository,
            contents,
            encryption,
            catalog,
            edits,
        }
    }

    pub async fn list(&self, caller: &Caller) -> DomainResult<Vec<EncryptedFile>> {
        self.repository.list(caller.user_id).await
    }

    /// The content of exactly this revision, which is the one its record describes.
    pub async fn read(&self, caller: &Caller, id: Uuid, revision: i64) -> DomainResult<ByteStream> {
        let file = self.find(caller, id, revision).await?;
        self.contents.open(file.content_id).await
    }

    /// Takes in content that [`EncryptedFileService::save`] gives to a file. Content that no file
    /// gets is deleted after an hour.
    pub async fn receive(&self, content: ByteStream) -> DomainResult<Uuid> {
        Ok(self.contents.receive(content).await?.id)
    }

    /// Stores a new file, or the next version of the file with this `revision`. `replaces` is the
    /// plain file in Inkspace Storage that this one was made from. It is deleted.
    pub async fn save(
        &self,
        caller: &Caller,
        id: Uuid,
        revision: Option<i64>,
        content_id: Uuid,
        record: SealedRecord,
        replaces: Option<&DocumentPath>,
    ) -> DomainResult<EncryptedFile> {
        if record.sealed.len() > MAX_SEALED_LENGTH {
            return Err(DomainError::validation("The record is too long.").with_field("sealed"));
        }
        self.encryption
            .admit(caller.user_id, Some(&record.kid))
            .await?;
        drop(self.contents.open(content_id).await?);
        let before = match revision {
            Some(revision) => Some(self.find(caller, id, revision).await?),
            None => None,
        };
        let plain = match replaces {
            Some(path) => {
                self.edits
                    .settle(caller, &SourceId::my_files(), path)
                    .await?;
                let mine = self.catalog.find(caller, &SourceId::my_files()).await?;
                // Another device can have encrypted it already.
                mine.stat(path).await?;
                Some((mine, path))
            }
            None => None,
        };
        let file = EncryptedFile {
            id,
            user_id: caller.user_id,
            revision: revision.unwrap_or_default() + 1,
            content_id,
            record,
        };
        if !self.repository.save(&file).await? {
            return Err(changed());
        }
        if let Some(before) = before {
            self.contents.remove(before.content_id).await?;
        }
        if let Some((mine, path)) = plain {
            mine.delete(path).await?;
        }
        Ok(file)
    }

    pub async fn delete(&self, caller: &Caller, id: Uuid, revision: i64) -> DomainResult<()> {
        let file = self.find(caller, id, revision).await?;
        if !self.repository.delete(caller.user_id, id, revision).await? {
            return Err(changed());
        }
        self.contents.remove(file.content_id).await
    }

    /// Puts a file back in Inkspace Storage as `content`, which the browser opened, for a person who turns
    /// encryption off. Never replaces a file.
    pub async fn restore(
        &self,
        caller: &Caller,
        id: Uuid,
        revision: i64,
        path: &DocumentPath,
        content: ByteStream,
        size: u64,
    ) -> DomainResult<Entry> {
        check_document(path)?;
        self.find(caller, id, revision).await?;
        let mine = self.catalog.find(caller, &SourceId::my_files()).await?;
        let entry = mine
            .write(path, content, size, Replace::Never, None)
            .await?;
        self.delete(caller, id, revision).await?;
        Ok(entry)
    }

    /// Deletes content that no file uses, left behind by an interruption. Run it every hour.
    pub async fn sweep(&self) -> DomainResult<()> {
        let keep = self.repository.list_content().await?;
        self.contents.prune(&keep).await
    }

    async fn find(&self, caller: &Caller, id: Uuid, revision: i64) -> DomainResult<EncryptedFile> {
        let file = self.repository.find(caller.user_id, id).await?;
        let file = file.ok_or_else(|| DomainError::not_found("File", id))?;
        if file.revision == revision {
            Ok(file)
        } else {
            Err(changed())
        }
    }
}

fn changed() -> DomainError {
    DomainError::business_rule(
        "This file was changed in another window or on another device.",
        CHANGED,
    )
}
