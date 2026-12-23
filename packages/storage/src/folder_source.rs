use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::io;
use std::path::PathBuf;
use std::time::SystemTime;

use async_trait::async_trait;
use cap_std::ambient_authority;
use cap_std::fs::{Dir, Metadata, OpenOptions, OpenOptionsExt};
use inkspace_core::{
    ByteStream, DocumentFilter, DocumentPath, DomainError, DomainResult, Entry, Locking, OpenFile,
    Replace, Source, SourceInfo, SourceKind, error,
};
use rustix::fs::OFlags;
use tokio_util::io::ReaderStream;

use crate::disk::{Staged, blocking, disk_error, receive, revision, wrong_kind};

/// Bytes read from disk at a time.
const READ_SIZE: usize = 128 * 1024;
/// A search ends after this many entries, so a huge folder cannot keep the disk busy.
const MAX_VISITED: usize = 200_000;

/// A folder on this machine.
#[derive(Clone, Debug)]
pub struct FolderSource {
    info: SourceInfo,
    root: PathBuf,
    max_file_size: u64,
}

impl FolderSource {
    pub fn new(info: SourceInfo, root: PathBuf, max_file_size: u64) -> Self {
        Self {
            info,
            root,
            max_file_size,
        }
    }

    /// Opened for each operation, so a disk that is mounted later is found.
    fn open_root(&self) -> DomainResult<Dir> {
        // A person's folder appears with their first file.
        if self.info.kind == SourceKind::MyFiles {
            std::fs::create_dir_all(&self.root)
                .map_err(|error| DomainError::internal("storage.folder.create", error))?;
        }
        Dir::open_ambient_dir(&self.root, ambient_authority()).map_err(|error| {
            tracing::error!(source = %self.info.id, error = %error, "storage.folder.unavailable");
            error::unavailable(&self.info.name)
        })
    }

    fn open_folder(&self, path: &DocumentPath) -> DomainResult<Dir> {
        let root = self.open_root()?;
        if path.is_root() {
            return Ok(root);
        }
        root.open_dir(path.as_str())
            .map_err(|error| disk_error(error, path))
    }

    fn inspect(&self, folder: &Dir, path: &DocumentPath) -> io::Result<Entry> {
        let metadata = folder.metadata(path.name())?;
        Ok(self.describe(path.clone(), &metadata))
    }

    fn describe(&self, path: DocumentPath, metadata: &Metadata) -> Entry {
        let is_folder = metadata.is_dir();
        Entry {
            path,
            is_folder,
            size: if is_folder { 0 } else { metadata.len() },
            modified: metadata.modified().ok().map(|time| time.into_std()),
            revision: revision(metadata),
            can_write: self.info.is_writable && !metadata.permissions().readonly(),
            is_external: false,
        }
    }

    fn entry(&self, path: &DocumentPath) -> DomainResult<Entry> {
        if path.is_root() {
            let metadata = self
                .open_root()?
                .dir_metadata()
                .map_err(|error| disk_error(error, path))?;
            return Ok(self.describe(path.clone(), &metadata));
        }
        self.inspect(&self.open_folder(&path.parent())?, path)
            .map_err(|error| disk_error(error, path))
    }

    /// The files and folders in a folder. Hidden ones, links and special files are left out.
    fn children(&self, folder: &Dir, path: &DocumentPath) -> io::Result<Vec<Entry>> {
        let mut entries = Vec::new();
        for child in folder.entries()? {
            let child = child?;
            let kind = child.file_type()?;
            let Ok(name) = child.file_name().into_string() else {
                tracing::warn!(source = %self.info.id, "storage.name.not-utf8");
                continue;
            };
            if name.starts_with('.') || !(kind.is_dir() || kind.is_file()) {
                continue;
            }
            let Ok(child) = path.child(&name) else {
                continue;
            };
            match self.inspect(folder, &child) {
                Ok(entry) => entries.push(entry),
                // Deleted since the folder was read.
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(entries)
    }

    /// Walks the whole folder and keeps the newest matches.
    fn search(&self, filter: &DocumentFilter) -> DomainResult<Vec<Entry>> {
        let mut newest: BinaryHeap<Reverse<(Option<SystemTime>, DocumentPath)>> = BinaryHeap::new();
        let mut folders = vec![DocumentPath::root()];
        let mut visited = 0;
        while let Some(path) = folders.pop() {
            let children = self.open_folder(&path).and_then(|folder| {
                self.children(&folder, &path)
                    .map_err(|error| disk_error(error, &path))
            });
            let children = match children {
                Ok(children) => children,
                Err(error) if path.is_root() => return Err(error),
                // One unreadable folder does not hide the others.
                Err(error) => {
                    tracing::warn!(source = %self.info.id, error = %error, "storage.search.skipped");
                    continue;
                }
            };
            visited += children.len();
            for child in children {
                if child.is_folder {
                    folders.push(child.path);
                } else if filter.matches(child.path.name()) {
                    newest.push(Reverse((child.modified, child.path)));
                    if newest.len() > filter.limit {
                        newest.pop();
                    }
                }
            }
            if visited > MAX_VISITED {
                tracing::warn!(source = %self.info.id, "storage.search.stopped");
                break;
            }
        }
        let found = newest.into_sorted_vec().into_iter();
        Ok(found
            .filter_map(|Reverse((_, path))| self.entry(&path).ok())
            .collect())
    }

    fn open(&self, path: &DocumentPath) -> DomainResult<(Entry, std::fs::File)> {
        if path.is_root() {
            return Err(wrong_kind(path));
        }
        // Without `NONBLOCK`, opening a named pipe waits for a writer.
        let nonblocking = i32::try_from(OFlags::NONBLOCK.bits()).unwrap_or_default();
        let file = self
            .open_folder(&path.parent())?
            .open_with(
                path.name(),
                OpenOptions::new().read(true).custom_flags(nonblocking),
            )
            .map_err(|error| disk_error(error, path))?;
        let metadata = file.metadata().map_err(|error| disk_error(error, path))?;
        if !metadata.is_file() {
            return Err(wrong_kind(path));
        }
        Ok((self.describe(path.clone(), &metadata), file.into_std()))
    }

    fn check_writable(&self) -> DomainResult<()> {
        if self.info.is_writable {
            Ok(())
        } else {
            Err(error::read_only(&self.info.name))
        }
    }

    /// The folder a new version of `path` goes to. Inkspace Storage grows folders as they are named.
    fn destination(&self, path: &DocumentPath) -> DomainResult<Dir> {
        let parent = path.parent();
        if self.info.kind == SourceKind::MyFiles && !parent.is_root() {
            self.open_root()?
                .create_dir_all(parent.as_str())
                .map_err(|error| disk_error(error, path))?;
        }
        self.open_folder(&parent)
    }
}

#[async_trait]
impl Source for FolderSource {
    fn info(&self) -> &SourceInfo {
        &self.info
    }

    async fn stat(&self, path: &DocumentPath) -> DomainResult<Entry> {
        let (source, path) = (self.clone(), path.clone());
        blocking(move || source.entry(&path)).await
    }

    async fn list(&self, folder: &DocumentPath) -> DomainResult<Vec<Entry>> {
        let (source, path) = (self.clone(), folder.clone());
        blocking(move || {
            source
                .children(&source.open_folder(&path)?, &path)
                .map_err(|error| disk_error(error, &path))
        })
        .await
    }

    async fn find(&self, filter: &DocumentFilter) -> DomainResult<Vec<Entry>> {
        let (source, filter) = (self.clone(), filter.clone());
        blocking(move || source.search(&filter)).await
    }

    async fn read(&self, path: &DocumentPath) -> DomainResult<OpenFile> {
        let (source, path) = (self.clone(), path.clone());
        let (entry, file) = blocking(move || source.open(&path)).await?;
        let file = tokio::fs::File::from_std(file);
        Ok(OpenFile {
            entry,
            content: Box::pin(ReaderStream::with_capacity(file, READ_SIZE)),
        })
    }

    async fn write(
        &self,
        path: &DocumentPath,
        content: ByteStream,
        _size: u64,
        replace: Replace,
        _lock: Option<&str>,
    ) -> DomainResult<Entry> {
        self.check_writable()?;
        let (source, target) = (self.clone(), path.clone());
        let (staged, file) = blocking(move || {
            let staged = Staged::new(source.destination(&target)?);
            let file = staged
                .create()
                .map_err(|error| disk_error(error, &target))?;
            Ok((staged, file))
        })
        .await?;
        receive(file.into_std(), content, self.max_file_size, |_| {})
            .await
            .map_err(|error| disk_error(error, path))?;
        let (source, target) = (self.clone(), path.clone());
        blocking(move || {
            let metadata = staged.publish(&target, &replace)?;
            Ok(source.describe(target, &metadata))
        })
        .await
    }

    async fn delete(&self, path: &DocumentPath) -> DomainResult<()> {
        self.check_writable()?;
        let (source, path) = (self.clone(), path.clone());
        blocking(move || {
            source
                .open_folder(&path.parent())?
                .remove_file(path.name())
                .map_err(|error| disk_error(error, &path))
        })
        .await
    }

    async fn lock(&self, _path: &DocumentPath) -> DomainResult<Locking> {
        Ok(Locking::Unsupported)
    }

    async fn refresh_lock(&self, path: &DocumentPath, _token: &str) -> DomainResult<()> {
        Err(error::locked(path))
    }

    async fn unlock(&self, _path: &DocumentPath, _token: &str) -> DomainResult<()> {
        Ok(())
    }

    async fn resolve(&self, _link: &str) -> DomainResult<Option<DocumentPath>> {
        Ok(None)
    }
}

#[cfg(test)]
mod tests;
