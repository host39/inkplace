use std::cmp::Reverse;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use futures_util::future::join_all;
use futures_util::{StreamExt, stream};

use crate::domains::connections::ConnectionService;
use crate::domains::library::entities::{
    DocumentKind, DocumentPath, Entry, Opened, SourceId, SourceInfo, SourceKind,
};
use crate::domains::library::error::{read_only, unavailable};
use crate::domains::library::repositories::{
    ByteStream, DocumentFilter, OpenFile, OpenedRepository, Replace, Source,
};
use crate::domains::library::services::SourceCatalog;
use crate::ports::accounts::Caller;
use crate::ports::encryption::Encryption;
use crate::shared::errors::{DomainError, DomainResult};

/// How long the combined list waits for one source.
pub(super) const PATIENCE: Duration = Duration::from_secs(10);
/// How many documents a person opened are looked up when they are not among the newest of a source.
const MAX_LOOKUPS: usize = 40;
const LOOKUPS_AT_ONCE: usize = 8;

/// A document and the source it lives in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Found {
    pub source: SourceId,
    pub entry: Entry,
    /// When this person last opened it here.
    pub opened_at: Option<SystemTime>,
    /// `false` while its source does not answer. Then only its place is known.
    pub is_reachable: bool,
}

impl Found {
    pub(crate) fn new(source: SourceId, entry: Entry) -> Self {
        Self {
            source,
            entry,
            opened_at: None,
            is_reachable: true,
        }
    }

    /// A document of `source`, of which the person opened `opened`.
    fn in_source<'a>(
        source: &SourceId,
        entry: Entry,
        mut opened: impl Iterator<Item = &'a Opened>,
    ) -> Self {
        let last = opened.find(|opened| opened.path == entry.path);
        Self {
            opened_at: last.map(|opened| opened.at),
            ..Self::new(source.clone(), entry)
        }
    }

    /// What is left of a document whose source does not answer.
    fn remembered(opened: &Opened) -> Self {
        Self {
            source: opened.source.clone(),
            entry: Entry {
                path: opened.path.clone(),
                is_folder: false,
                size: 0,
                modified: None,
                revision: String::new(),
                can_write: false,
                is_external: false,
            },
            opened_at: Some(opened.at),
            is_reachable: false,
        }
    }
}

/// Whether a source contributed to a [`Listing`].
#[derive(Debug)]
pub struct SourceStatus {
    pub info: SourceInfo,
    /// Why its documents are missing.
    pub problem: Option<DomainError>,
}

#[derive(Debug)]
pub struct Listing {
    /// What the person opened last comes first, then the newest.
    pub documents: Vec<Found>,
    pub sources: Vec<SourceStatus>,
}

/// Finds, opens and stores documents across the sources of a person.
pub struct LibraryService {
    catalog: Arc<SourceCatalog>,
    connections: Arc<ConnectionService>,
    encryption: Arc<dyn Encryption>,
    opened: Arc<dyn OpenedRepository>,
}

impl LibraryService {
    pub fn new(
        catalog: Arc<SourceCatalog>,
        connections: Arc<ConnectionService>,
        encryption: Arc<dyn Encryption>,
        opened: Arc<dyn OpenedRepository>,
    ) -> Self {
        Self {
            catalog,
            connections,
            encryption,
            opened,
        }
    }

    pub async fn sources(&self, caller: &Caller) -> DomainResult<Vec<SourceInfo>> {
        let sources = self.catalog.all(caller).await?;
        Ok(sources.iter().map(|source| source.info().clone()).collect())
    }

    /// Documents of one source, or of all of them. A source that fails is reported and leaves the
    /// others alone. What the person opened there stays listed.
    pub async fn documents(
        &self,
        caller: &Caller,
        source: Option<&SourceId>,
        filter: &DocumentFilter,
    ) -> DomainResult<Listing> {
        let sources = match source {
            Some(id) => vec![self.catalog.find(caller, id).await?],
            None => self.catalog.all(caller).await?,
        };
        let opened = self.opened.list(caller.user_id).await?;
        let searches = sources.iter().map(|source| {
            let id = &source.info().id;
            let opened: Vec<_> = opened
                .iter()
                .filter(|opened| opened.source == *id && filter.matches(opened.path.name()))
                .collect();
            self.look_in(caller, source.as_ref(), filter, opened)
        });

        let mut listing = Listing {
            documents: Vec::new(),
            sources: Vec::new(),
        };
        for (source, (documents, problem)) in sources.iter().zip(join_all(searches).await) {
            let info = source.info().clone();
            if let Some(error) = &problem {
                tracing::warn!(source = %info.id, error = %error, "library.source.failed");
            }
            listing.documents.extend(documents);
            listing.sources.push(SourceStatus { info, problem });
        }
        listing
            .documents
            .sort_by_key(|found| Reverse((found.opened_at, found.entry.modified)));
        listing.documents.truncate(filter.limit);
        Ok(listing)
    }

    /// The matches in one source, and why there are no more. `opened` is what the person opened
    /// there, newest first.
    async fn look_in(
        &self,
        caller: &Caller,
        source: &dyn Source,
        filter: &DocumentFilter,
        opened: Vec<&Opened>,
    ) -> (Vec<Found>, Option<DomainError>) {
        let found = tokio::time::timeout(PATIENCE, source.find(filter))
            .await
            .unwrap_or_else(|_| Err(unavailable(&source.info().name)));
        let mut entries = match found {
            Ok(entries) => entries,
            Err(error) => {
                let remembered = opened.into_iter().map(Found::remembered).collect();
                return (remembered, Some(error));
            }
        };
        let missing = opened
            .iter()
            .filter(|opened| !entries.iter().any(|entry| entry.path == opened.path))
            .take(MAX_LOOKUPS)
            .map(|opened| async { (opened.path.clone(), source.stat(&opened.path).await) });
        let lookups: Vec<_> = stream::iter(missing.collect::<Vec<_>>())
            .buffer_unordered(LOOKUPS_AT_ONCE)
            .take_until(tokio::time::sleep(PATIENCE))
            .collect()
            .await;
        for (path, entry) in lookups {
            match entry {
                Ok(entry) => entries.push(entry),
                Err(DomainError::EntityNotFound { .. }) => {
                    self.forget(caller, &source.info().id, &path).await;
                }
                Err(error) => tracing::warn!(error = %error, "library.lookup.failed"),
            }
        }
        let documents = entries
            .into_iter()
            .map(|entry| Found::in_source(&source.info().id, entry, opened.iter().copied()));
        (documents.collect(), None)
    }

    /// What people opened is a convenience, so a failure here stops nothing.
    async fn forget(&self, caller: &Caller, source: &SourceId, path: &DocumentPath) {
        let user_id = caller.user_id;
        if let Err(error) = self.opened.forget(user_id, source, Some(path)).await {
            tracing::warn!(error = %error, "library.opened.forget-failed");
        }
    }

    /// The folders and documents in a folder: folders first, then by name.
    pub async fn browse(
        &self,
        caller: &Caller,
        source: &SourceId,
        folder: &DocumentPath,
    ) -> DomainResult<Vec<Found>> {
        let files = self.catalog.find(caller, source).await?;
        let mut entries = files.list(folder).await?;
        entries.retain(|entry| entry.is_folder || entry.kind().is_some());
        entries.sort_by_cached_key(|entry| {
            let name = entry.path.name();
            (!entry.is_folder, name.to_lowercase(), name.to_owned())
        });
        let mut opened = self.opened.list(caller.user_id).await?;
        opened.retain(|opened| opened.source == *source);
        let found = entries
            .into_iter()
            .map(|entry| Found::in_source(source, entry, opened.iter()));
        Ok(found.collect())
    }

    pub async fn read(
        &self,
        caller: &Caller,
        source: &SourceId,
        path: &DocumentPath,
    ) -> DomainResult<OpenFile> {
        check_document(path)?;
        self.catalog.find(caller, source).await?.read(path).await
    }

    /// Stores a new document. Never replaces one.
    pub async fn add(
        &self,
        caller: &Caller,
        source: &SourceId,
        path: &DocumentPath,
        content: ByteStream,
        size: u64,
    ) -> DomainResult<Entry> {
        check_document(path)?;
        let source = self.catalog.find(caller, source).await?;
        writable(source.as_ref())?;
        if source.info().kind == SourceKind::MyFiles {
            self.encryption.admit(caller.user_id, None).await?;
        }
        let entry = source
            .write(path, content, size, Replace::Never, None)
            .await?;
        let opened = Opened {
            source: source.info().id.clone(),
            path: entry.path.clone(),
            at: SystemTime::now(),
        };
        self.opened.record(caller.user_id, &opened).await?;
        Ok(entry)
    }

    /// Deletes a document that is kept on the service. Other sources have their own bins, so files
    /// there are deleted where they live.
    pub async fn delete(
        &self,
        caller: &Caller,
        source: &SourceId,
        path: &DocumentPath,
    ) -> DomainResult<()> {
        check_document(path)?;
        let source = self.catalog.find(caller, source).await?;
        if source.info().kind != SourceKind::MyFiles {
            return Err(DomainError::forbidden(format!(
                "Delete files of '{}' there.",
                source.info().name
            )));
        }
        source.delete(path).await?;
        self.forget(caller, &source.info().id, path).await;
        Ok(())
    }

    /// The document a pasted link points to.
    pub async fn resolve(&self, caller: &Caller, link: &str) -> DomainResult<Found> {
        let link = link.trim();
        let server = self.connections.server_of(link).ok_or_else(|| {
            DomainError::business_rule(
                "This link does not lead to a server that is set up here.",
                "LINK_NOT_RECOGNIZED",
            )
        })?;
        let sources = self.connections.sources_on(caller, &server.id).await?;
        if sources.is_empty() {
            return Err(DomainError::business_rule(
                format!(
                    "Connect your account on '{}' to open this link.",
                    server.name
                ),
                "NOT_CONNECTED",
            ));
        }
        let mut problem = None;
        for source in sources {
            match locate(source.as_ref(), link).await {
                Ok(Some(entry)) => {
                    check_document(&entry.path)?;
                    return Ok(Found::new(source.info().id.clone(), entry));
                }
                Ok(None) => {}
                Err(error) => problem = Some(error),
            }
        }
        Err(problem.unwrap_or_else(|| {
            DomainError::business_rule(
                format!(
                    "This link does not lead to a file your account on '{}' can open.",
                    server.name
                ),
                "LINK_NOT_FOUND",
            )
        }))
    }
}

async fn locate(source: &dyn Source, link: &str) -> DomainResult<Option<Entry>> {
    match source.resolve(link).await? {
        Some(path) => source.stat(&path).await.map(Some),
        None => Ok(None),
    }
}

/// Refuses paths no editor opens.
pub fn check_document(path: &DocumentPath) -> DomainResult<()> {
    if DocumentKind::of(path.name()).is_some() {
        Ok(())
    } else {
        Err(DomainError::business_rule(
            "Only documents, spreadsheets and presentations are supported.",
            "NOT_A_DOCUMENT",
        ))
    }
}

fn writable(source: &dyn Source) -> DomainResult<()> {
    if source.info().is_writable {
        Ok(())
    } else {
        Err(read_only(&source.info().name))
    }
}
