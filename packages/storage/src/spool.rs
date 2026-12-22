use std::io::{self, ErrorKind};
use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;
use inkspace_core::{ByteStream, DomainError, DomainResult, SpoolStore, Spooled};
use sha2::{Digest, Sha256};
use tokio_util::io::ReaderStream;
use uuid::Uuid;

use crate::disk::{receive, too_large};

/// Content younger than this may belong to a request that is still running.
const PRUNE_AGE: Duration = Duration::from_secs(60 * 60);

/// Content on its way, one file each in a folder of its own.
#[derive(Clone, Debug)]
pub struct DiskSpool {
    folder: PathBuf,
    max_file_size: u64,
}

impl DiskSpool {
    /// Creates the folder when it is missing.
    pub fn open(folder: PathBuf, max_file_size: u64) -> io::Result<Self> {
        std::fs::create_dir_all(&folder)?;
        Ok(Self {
            folder,
            max_file_size,
        })
    }

    fn path(&self, id: Uuid) -> PathBuf {
        self.folder.join(id.to_string())
    }
}

#[async_trait]
impl SpoolStore for DiskSpool {
    async fn receive(&self, content: ByteStream) -> DomainResult<Spooled> {
        let id = Uuid::new_v4();
        let file = tokio::fs::File::create_new(self.path(id))
            .await
            .map_err(failed)?
            .into_std()
            .await;
        let mut hasher = Sha256::new();
        let received = receive(file, content, self.max_file_size, |chunk| {
            hasher.update(chunk);
        })
        .await;
        match received {
            Ok(size) => Ok(Spooled {
                id,
                size,
                sha256: hasher.finalize().to_vec(),
            }),
            Err(error) => {
                self.remove(id).await?;
                Err(failed(error))
            }
        }
    }

    async fn open(&self, id: Uuid) -> DomainResult<ByteStream> {
        let file = match tokio::fs::File::open(self.path(id)).await {
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err(DomainError::not_found("Content", id));
            }
            opened => opened.map_err(failed)?,
        };
        Ok(Box::pin(ReaderStream::new(file)))
    }

    async fn remove(&self, id: Uuid) -> DomainResult<()> {
        match tokio::fs::remove_file(self.path(id)).await {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(failed(error)),
            _ => Ok(()),
        }
    }

    async fn prune(&self, keep: &[Uuid]) -> DomainResult<()> {
        let mut files = tokio::fs::read_dir(&self.folder).await.map_err(failed)?;
        while let Some(file) = files.next_entry().await.map_err(failed)? {
            let id = file
                .file_name()
                .to_str()
                .and_then(|name| Uuid::try_parse(name).ok());
            let Some(id) = id.filter(|id| !keep.contains(id)) else {
                continue;
            };
            let age = file
                .metadata()
                .await
                .and_then(|metadata| metadata.modified())
                .ok()
                .and_then(|modified| modified.elapsed().ok());
            if age.is_some_and(|age| age > PRUNE_AGE) {
                self.remove(id).await?;
            }
        }
        Ok(())
    }
}

fn failed(error: io::Error) -> DomainError {
    match error.kind() {
        ErrorKind::FileTooLarge => too_large(),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => {
            DomainError::unavailable("The disk of this server is full.", "STORAGE_FULL")
        }
        _ => DomainError::internal("storage.spool.failed", error),
    }
}

#[cfg(test)]
mod tests {
    use futures_util::{TryStreamExt, stream};

    use super::*;

    fn bytes(parts: &[&'static str]) -> ByteStream {
        let parts: Vec<_> = parts.iter().map(|part| Ok((*part).into())).collect();
        Box::pin(stream::iter(parts))
    }

    #[tokio::test]
    async fn keeps_content_until_it_is_removed() {
        let folder = tempfile::tempdir().expect("folder");
        let spool = DiskSpool::open(folder.path().join("spool"), 10).expect("spool");
        let content = spool.receive(bytes(&["ab", "c"])).await.expect("received");
        assert_eq!(content.size, 3);
        assert_eq!(content.sha256, Sha256::digest("abc").to_vec());

        let open = spool.open(content.id).await.expect("open");
        spool.prune(&[]).await.expect("young content stays");
        spool.remove(content.id).await.expect("removed");
        let read: Vec<_> = open.try_collect().await.expect("still readable");
        assert_eq!(read.concat(), b"abc");
        assert!(spool.open(content.id).await.is_err());
    }

    #[tokio::test]
    async fn leaves_nothing_behind_when_content_is_too_large() {
        let folder = tempfile::tempdir().expect("folder");
        let spool = DiskSpool::open(folder.path().to_owned(), 2).expect("spool");
        let error = spool.receive(bytes(&["ab", "c"])).await.expect_err("large");
        assert_eq!(error.code(), "FILE_TOO_LARGE");
        assert_eq!(folder.path().read_dir().expect("folder").count(), 0);
    }
}
