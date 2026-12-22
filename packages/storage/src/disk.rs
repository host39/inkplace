use std::io::{self, ErrorKind};

use cap_std::fs::{Dir, File, Metadata, MetadataExt, OpenOptions};
use futures_util::StreamExt;
use inkspace_core::{
    ByteStream, DocumentPath, DomainError, DomainResult, Replace, STAGING_PREFIX, error,
};
use rustix::fs::{AtFlags, RenameFlags, linkat, renameat_with, unlinkat};
use rustix::io::Errno;
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

/// Turns a disk error about `path` into the message a client can act on.
pub fn disk_error(error: io::Error, path: &DocumentPath) -> DomainError {
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => error::missing(path),
        ErrorKind::AlreadyExists => error::exists(path),
        ErrorKind::IsADirectory => wrong_kind(path),
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => {
            tracing::warn!(error = %error, "storage.access.denied");
            DomainError::forbidden(format!("The disk does not allow this with '{path}'."))
        }
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => {
            DomainError::business_rule("There is not enough space on the disk.", "STORAGE_FULL")
        }
        // An upload that stops early, not a failure of the disk.
        ErrorKind::UnexpectedEof
        | ErrorKind::ConnectionReset
        | ErrorKind::BrokenPipe
        | ErrorKind::TimedOut => DomainError::new(
            "The upload stopped before the file was complete.",
            "UPLOAD_INTERRUPTED",
        ),
        ErrorKind::FileTooLarge => too_large(),
        ErrorKind::InvalidFilename => {
            DomainError::validation("The name is too long or not allowed on this disk.")
                .with_field("path")
        }
        _ => DomainError::internal("storage.disk.failed", error),
    }
}

pub fn too_large() -> DomainError {
    DomainError::business_rule(
        "The file is larger than this server accepts.",
        "FILE_TOO_LARGE",
    )
}

pub fn wrong_kind(path: &DocumentPath) -> DomainError {
    DomainError::business_rule(format!("'{path}' is not a file."), "WRONG_ENTRY_KIND")
}

/// File system calls wait for the disk, so they run on the blocking pool.
pub async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> DomainResult<T> + Send + 'static,
) -> DomainResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| DomainError::internal("storage.task.failed", error))?
}

/// Writes `content` to the disk and returns its size. `seen` gets every piece.
pub async fn receive(
    file: std::fs::File,
    mut content: ByteStream,
    limit: u64,
    mut seen: impl FnMut(&[u8]),
) -> io::Result<u64> {
    let mut file = tokio::fs::File::from_std(file);
    let mut size = 0;
    while let Some(chunk) = content.next().await {
        let chunk = chunk?;
        size += chunk.len() as u64;
        if size > limit {
            return Err(ErrorKind::FileTooLarge.into());
        }
        seen(&chunk);
        file.write_all(&chunk).await?;
    }
    file.sync_all().await?;
    Ok(size)
}

pub fn revision(metadata: &Metadata) -> String {
    format!(
        "{:x}-{:x}-{:x}{:08x}",
        metadata.ino(),
        metadata.len(),
        metadata.mtime(),
        metadata.mtime_nsec()
    )
}

/// Unfinished content next to its destination. Dropping it before [`Staged::publish`] deletes it.
pub struct Staged {
    folder: Dir,
    name: String,
    published: bool,
}

impl Staged {
    pub fn new(folder: Dir) -> Self {
        Self {
            folder,
            name: format!("{STAGING_PREFIX}{}", Uuid::new_v4()),
            published: false,
        }
    }

    pub fn create(&self) -> io::Result<File> {
        self.folder
            .open_with(&self.name, OpenOptions::new().write(true).create_new(true))
    }

    /// Gives the content its name. The caller has already written it to disk. Returns the metadata
    /// of this content, whatever another program does to the file afterwards.
    pub fn publish(mut self, path: &DocumentPath, replace: &Replace) -> DomainResult<Metadata> {
        let failed = |error| disk_error(error, path);
        let metadata = match replace {
            Replace::Never => {
                let metadata = self.folder.metadata(&self.name).map_err(failed)?;
                rename_new(&self.folder, &self.name, path.name()).map_err(failed)?;
                metadata
            }
            Replace::Revision(expected) => {
                let current = self.folder.symlink_metadata(path.name()).map_err(failed)?;
                if revision(&current) != *expected {
                    return Err(error::changed(path));
                }
                // The new file replaces the old one, so it takes over who may use it.
                self.folder
                    .set_permissions(&self.name, current.permissions())
                    .map_err(failed)?;
                let metadata = self.folder.metadata(&self.name).map_err(failed)?;
                self.folder
                    .rename(&self.name, &self.folder, path.name())
                    .map_err(failed)?;
                metadata
            }
        };
        self.published = true;
        // Makes the rename survive a power loss.
        self.folder
            .open(".")
            .and_then(|folder| folder.sync_all())
            .map_err(failed)?;
        Ok(metadata)
    }
}

impl Drop for Staged {
    fn drop(&mut self) {
        if self.published {
            return;
        }
        if let Err(error) = self.folder.remove_file(&self.name)
            && error.kind() != ErrorKind::NotFound
        {
            tracing::warn!(error = %error, name = self.name, "storage.staging.cleanup.failed");
        }
    }
}

/// A rename that fails when the target exists.
fn rename_new(folder: &Dir, from: &str, to: &str) -> io::Result<()> {
    match renameat_with(folder, from, folder, to, RenameFlags::NOREPLACE) {
        // Some network and older disk formats lack the flag. A hard link also never replaces.
        Err(Errno::INVAL | Errno::NOSYS | Errno::NOTSUP) => {
            linkat(folder, from, folder, to, AtFlags::empty())?;
            Ok(unlinkat(folder, from, AtFlags::empty())?)
        }
        result => Ok(result?),
    }
}
