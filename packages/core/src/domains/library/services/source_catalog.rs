use std::sync::Arc;

use crate::domains::connections::ConnectionService;
use crate::domains::library::entities::SourceId;
use crate::domains::library::repositories::{LocalFiles, Source};
use crate::ports::accounts::Caller;
use crate::shared::errors::{DomainError, DomainResult};

/// Every source a person may use. Nothing reaches a file except through a source found here.
pub struct SourceCatalog {
    local: Arc<dyn LocalFiles>,
    connections: Arc<ConnectionService>,
}

impl SourceCatalog {
    pub fn new(local: Arc<dyn LocalFiles>, connections: Arc<ConnectionService>) -> Self {
        Self { local, connections }
    }

    pub fn connections(&self) -> &ConnectionService {
        &self.connections
    }

    /// Files on the service first, then folders of the server, then connected accounts.
    pub async fn all(&self, caller: &Caller) -> DomainResult<Vec<Arc<dyn Source>>> {
        let mut sources = vec![self.local.my_files(caller)];
        sources.extend(self.local.folders(caller));
        sources.extend(self.connections.sources(caller).await?);
        Ok(sources)
    }

    pub async fn find(&self, caller: &Caller, id: &SourceId) -> DomainResult<Arc<dyn Source>> {
        let found = match id.as_connection() {
            Some(connection) => self.connections.source(caller, connection).await?,
            None if *id == SourceId::my_files() => Some(self.local.my_files(caller)),
            None => self
                .local
                .folders(caller)
                .into_iter()
                .find(|folder| folder.info().id == *id),
        };
        found.ok_or_else(|| DomainError::not_found("Source", id.as_str()))
    }
}
