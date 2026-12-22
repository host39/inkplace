use std::cmp::Reverse;
use std::sync::Arc;
use std::time::Duration;

use futures_util::future::join_all;

use crate::domains::connections::ConnectionService;
use crate::domains::library::entities::{
    DocumentKind, DocumentPath, Entry, SourceId, SourceInfo, SourceKind,
};
use crate::domains::library::error::{read_only, unavailable};
use crate::domains::library::repositories::{
    ByteStream, DocumentFilter, OpenFile, Replace, Source,
};
use crate::domains::library::services::SourceCatalog;
use crate::ports::accounts::Caller;
use crate::ports::encryption::Encryption;
use crate::shared::errors::{DomainError, DomainResult};

/// How long the combined list waits for one source.
const PATIENCE: Duration = Duration::from_secs(10);

/// A document and the source it lives in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Found {
    pub source: SourceId,
    pub entry: Entry,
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
    /// Newest first.
    pub documents: Vec<Found>,
    pub sources: Vec<SourceStatus>,
}

/// Finds, opens and stores documents across the sources of a person.
pub struct LibraryService {
    catalog: Arc<SourceCatalog>,
    connections: Arc<ConnectionService>,
    encryption: Arc<dyn Encryption>,
}

impl LibraryService {
    pub fn new(
        catalog: Arc<SourceCatalog>,
        connections: Arc<ConnectionService>,
        encryption: Arc<dyn Encryption>,
    ) -> Self {
        Self {
            catalog,
            connections,
            encryption,
        }
    }

    pub async fn sources(&self, caller: &Caller) -> DomainResult<Vec<SourceInfo>> {
        let sources = self.catalog.all(caller).await?;
        Ok(sources.iter().map(|source| source.info().clone()).collect())
    }

    /// Documents of one source, or of all of them. A source that fails is reported and leaves the
    /// others alone.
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
        let searches = sources.iter().map(|source| async {
            tokio::time::timeout(PATIENCE, source.find(filter))
                .await
                .unwrap_or_else(|_| Err(unavailable(&source.info().name)))
        });

        let mut listing = Listing {
            documents: Vec::new(),
            sources: Vec::new(),
        };
        for (source, found) in sources.iter().zip(join_all(searches).await) {
            let info = source.info().clone();
            let problem = match found {
                Ok(entries) => {
                    listing
                        .documents
                        .extend(entries.into_iter().map(|entry| Found {
                            source: info.id.clone(),
                            entry,
                        }));
                    None
                }
                Err(error) => {
                    tracing::warn!(source = %info.id, error = %error, "library.source.failed");
                    Some(error)
                }
            };
            listing.sources.push(SourceStatus { info, problem });
        }
        listing
            .documents
            .sort_by_key(|found| Reverse(found.entry.modified));
        listing.documents.truncate(filter.limit);
        Ok(listing)
    }

    /// The folders and documents in a folder: folders first, then by name.
    pub async fn browse(
        &self,
        caller: &Caller,
        source: &SourceId,
        folder: &DocumentPath,
    ) -> DomainResult<Vec<Entry>> {
        let source = self.catalog.find(caller, source).await?;
        let mut entries = source.list(folder).await?;
        entries.retain(|entry| entry.is_folder || entry.kind().is_some());
        entries.sort_by_cached_key(|entry| {
            let name = entry.path.name();
            (!entry.is_folder, name.to_lowercase(), name.to_owned())
        });
        Ok(entries)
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
        source
            .write(path, content, size, Replace::Never, None)
            .await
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
        source.delete(path).await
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
                    return Ok(Found {
                        source: source.info().id.clone(),
                        entry,
                    });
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
