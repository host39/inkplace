use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use futures_util::future::join_all;
use uuid::Uuid;

use crate::domains::library::entities::{DocumentKind, Entry, SourceId};
use crate::domains::library::error::unavailable;
use crate::domains::library::repositories::{DocumentFilter, Source};
use crate::domains::library::services::SourceCatalog;
use crate::domains::library::services::library_service::PATIENCE;
use crate::ports::accounts::Caller;
use crate::shared::errors::{DomainError, DomainResult};

/// Counting stops here, so a huge source is not read to its end.
const MAX_COUNTED: usize = 2_000;
/// How long the count of another server is good enough for the navigation. Files on this one are
/// counted every time.
const FRESH_TIME: Duration = Duration::from_secs(60);

/// How many documents of each kind a source has.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Counts {
    pub documents: usize,
    pub spreadsheets: usize,
    pub presentations: usize,
    /// `false` when the source has more than were counted.
    pub is_complete: bool,
}

/// How a source answered the last time it was asked.
#[derive(Clone, Debug)]
pub struct SourceCheck {
    pub source: SourceId,
    /// From the last time it answered.
    pub counts: Option<Counts>,
    pub checked_at: SystemTime,
    /// The first check it did not answer.
    pub failing_since: Option<SystemTime>,
    pub problem: Option<Arc<DomainError>>,
}

/// Knows which sources answer and how much is in them. A restart forgets it.
pub struct SourceMonitor {
    catalog: Arc<SourceCatalog>,
    known: Mutex<HashMap<(Uuid, SourceId), SourceCheck>>,
}

impl SourceMonitor {
    pub fn new(catalog: Arc<SourceCatalog>) -> Self {
        Self {
            catalog,
            known: Mutex::default(),
        }
    }

    /// The state of every source of a person. Sources that answered a moment ago are not asked
    /// again, unless `is_forced`.
    pub async fn check(&self, caller: &Caller, is_forced: bool) -> DomainResult<Vec<SourceCheck>> {
        let sources = self.catalog.all(caller).await?;
        let checks = sources.iter().map(|source| async {
            let key = (caller.user_id, source.info().id.clone());
            let before = self.known().get(&key).cloned();
            let is_remote = source.info().kind.is_remote();
            if let Some(check) = &before
                && is_remote
                && !is_forced
                && check.problem.is_none()
                && check.checked_at + FRESH_TIME > SystemTime::now()
            {
                return check.clone();
            }
            let check = ask(source.as_ref(), before).await;
            self.known().insert(key, check.clone());
            check
        });
        let checks = join_all(checks).await;
        // Forgets accounts that were disconnected.
        self.known().retain(|(user_id, id), _| {
            *user_id != caller.user_id || sources.iter().any(|source| source.info().id == *id)
        });
        Ok(checks)
    }

    fn known(&self) -> MutexGuard<'_, HashMap<(Uuid, SourceId), SourceCheck>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

async fn ask(source: &dyn Source, before: Option<SourceCheck>) -> SourceCheck {
    let filter = DocumentFilter {
        limit: MAX_COUNTED,
        ..DocumentFilter::default()
    };
    let found = tokio::time::timeout(PATIENCE, source.find(&filter))
        .await
        .unwrap_or_else(|_| Err(unavailable(&source.info().name)));
    let now = SystemTime::now();
    let (counts, failing_since, problem) = match found {
        Ok(entries) => (Some(count(&entries)), None, None),
        Err(error) => (
            before.as_ref().and_then(|check| check.counts),
            before.and_then(|check| check.failing_since).or(Some(now)),
            Some(Arc::new(error)),
        ),
    };
    SourceCheck {
        source: source.info().id.clone(),
        counts,
        checked_at: now,
        failing_since,
        problem,
    }
}

fn count(entries: &[Entry]) -> Counts {
    let of = |kind| {
        let same = entries.iter().filter(|entry| entry.kind() == Some(kind));
        same.count()
    };
    Counts {
        documents: of(DocumentKind::Document),
        spreadsheets: of(DocumentKind::Spreadsheet),
        presentations: of(DocumentKind::Presentation),
        is_complete: entries.len() < MAX_COUNTED,
    }
}
