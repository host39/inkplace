use std::io;
use std::pin::Pin;

use async_trait::async_trait;
use bytes::Bytes;
use futures_core::Stream;

use crate::domains::library::entities::{DocumentKind, DocumentPath, Entry, SourceInfo};
use crate::shared::errors::DomainResult;

pub type ByteStream = Pin<Box<dyn Stream<Item = io::Result<Bytes>> + Send>>;

/// What happens to a file that is already at the destination.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Replace {
    Never,
    /// Only while the file still has this [`Entry::revision`].
    Revision(String),
}

/// Which documents [`Source::find`] looks for.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DocumentFilter {
    /// Every kind when `None`.
    pub kind: Option<DocumentKind>,
    /// Part of the file name, in any case.
    pub name: Option<String>,
    pub limit: usize,
}

impl DocumentFilter {
    pub fn kinds(&self) -> Vec<DocumentKind> {
        self.kind
            .map_or(DocumentKind::ALL.to_vec(), |kind| vec![kind])
    }

    pub fn matches(&self, name: &str) -> bool {
        DocumentKind::of(name).is_some_and(|kind| self.kind.is_none_or(|wanted| wanted == kind))
            && self
                .name
                .as_ref()
                .is_none_or(|part| name.to_lowercase().contains(&part.to_lowercase()))
    }
}

pub struct OpenFile {
    pub entry: Entry,
    pub content: ByteStream,
}

/// The answer to a request for a lock.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Locking {
    /// The token that proves the lock is ours.
    Locked(String),
    /// Someone else has the file. Their name, when the source tells.
    HeldByOther(Option<String>),
    /// The source has no locks that keep others out.
    Unsupported,
}

/// A place documents live in, seen with the rights of one person.
///
/// Failures use the codes in [`error`](crate::domains::library::error).
#[async_trait]
pub trait Source: Send + Sync {
    fn info(&self) -> &SourceInfo;

    async fn stat(&self, path: &DocumentPath) -> DomainResult<Entry>;

    /// The entries of a folder, in any order.
    async fn list(&self, folder: &DocumentPath) -> DomainResult<Vec<Entry>>;

    /// The newest documents that match, anywhere in the source.
    async fn find(&self, filter: &DocumentFilter) -> DomainResult<Vec<Entry>>;

    async fn read(&self, path: &DocumentPath) -> DomainResult<OpenFile>;

    /// Stores `size` bytes of `content`. `lock` is the token of a lock held on the file.
    async fn write(
        &self,
        path: &DocumentPath,
        content: ByteStream,
        size: u64,
        replace: Replace,
        lock: Option<&str>,
    ) -> DomainResult<Entry>;

    async fn delete(&self, path: &DocumentPath) -> DomainResult<()>;

    /// Locks a file for about half an hour.
    async fn lock(&self, path: &DocumentPath) -> DomainResult<Locking>;

    /// Extends a lock for another half hour.
    async fn refresh_lock(&self, path: &DocumentPath, token: &str) -> DomainResult<()>;

    async fn unlock(&self, path: &DocumentPath, token: &str) -> DomainResult<()>;

    /// The file a link of the source's own web interface points to. `None` when the link is not
    /// one of this source.
    async fn resolve(&self, link: &str) -> DomainResult<Option<DocumentPath>>;
}
