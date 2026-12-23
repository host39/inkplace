use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime};

use futures_util::{StreamExt, stream};
use tokio::sync::Semaphore;

use crate::domains::library::error::unavailable;
use crate::domains::library::{
    DocumentFilter, DocumentKind, Found, LibraryService, SourceId, SourceStatus,
};
use crate::domains::search::TextReader;
use crate::domains::search::text_cache::{TextCache, TextKey};
use crate::domains::search::words::{self, Snippet};
use crate::ports::accounts::Caller;
use crate::shared::errors::{DomainError, DomainResult};

const MAX_HITS: usize = 50;
/// In bytes. Every word is looked for in every document.
const MAX_QUERY: usize = 500;
/// The rest of a long question hardly changes which parts fit it.
const MAX_QUESTION_WORDS: usize = 30;
/// How many documents are read for a search: the ones a person opened last, then the newest.
const MAX_READ: usize = 200;
/// Larger files are found by name only.
const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024;
const MAX_CACHED: usize = 64 * 1024 * 1024;
/// Files that are read at the same time, for everyone together.
const READS_AT_ONCE: usize = 8;
/// A search answers with what it has after this time. What was read by then is remembered, so the
/// next search gets further.
const SEARCH_TIME: Duration = Duration::from_secs(8);
/// How much text goes to the assistant.
const PASSAGE_SIZE: usize = 1200;
const MAX_PASSAGES: usize = 10;
const MAX_PASSAGES_PER_FILE: usize = 3;

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SearchQuery {
    /// Words that the name or the text of a document has to have, all of them.
    pub text: String,
    pub kind: Option<DocumentKind>,
    pub source: Option<SourceId>,
    pub changed_after: Option<SystemTime>,
    pub changed_before: Option<SystemTime>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hit {
    pub found: Found,
    /// Where the words stand in the document. `None` when its name matches.
    pub snippet: Option<Snippet>,
}

#[derive(Debug)]
pub struct SearchResults {
    /// By name first, then by content.
    pub hits: Vec<Hit>,
    pub sources: Vec<SourceStatus>,
    /// `false` when there was no time to read every document.
    pub is_complete: bool,
}

/// A part of a document that may answer a question.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Passage {
    pub found: Found,
    pub text: String,
}

#[derive(Debug)]
pub struct Passages {
    /// Parts of the same document follow each other.
    pub passages: Vec<Passage>,
    pub sources: Vec<SourceStatus>,
}

pub struct SearchService {
    library: Arc<LibraryService>,
    reader: Arc<dyn TextReader>,
    texts: Mutex<TextCache>,
    reads: Semaphore,
}

impl SearchService {
    pub fn new(library: Arc<LibraryService>, reader: Arc<dyn TextReader>) -> Self {
        Self {
            library,
            reader,
            texts: Mutex::new(TextCache::new(MAX_CACHED)),
            reads: Semaphore::new(READS_AT_ONCE),
        }
    }

    pub async fn search(
        &self,
        caller: &Caller,
        query: &SearchQuery,
    ) -> DomainResult<SearchResults> {
        if query.text.len() > MAX_QUERY {
            return Err(DomainError::validation("Search for fewer words.").with_field("query"));
        }
        let words = words::words(&query.text);
        let source = query.source.as_ref();
        let newest = DocumentFilter {
            kind: query.kind,
            name: None,
            limit: MAX_READ,
        };
        // Sources look for one part of a name. The longest word leaves the fewest.
        let named = DocumentFilter {
            name: words.iter().max_by_key(|word| word.len()).cloned(),
            ..newest.clone()
        };
        let (listing, named) = if words.is_empty() {
            (self.library.documents(caller, source, &newest).await?, None)
        } else {
            let (newest, named) = tokio::join!(
                self.library.documents(caller, source, &newest),
                self.library.documents(caller, source, &named)
            );
            (newest?, Some(named?.documents))
        };

        let is_in_time = |found: &Found| {
            let changed = found.entry.modified;
            query
                .changed_after
                .is_none_or(|after| changed.is_some_and(|changed| changed >= after))
                && query
                    .changed_before
                    .is_none_or(|before| changed.is_some_and(|changed| changed < before))
        };
        let by_name = |found: Found| Hit {
            found,
            snippet: None,
        };
        let documents = listing.documents.into_iter().filter(is_in_time);
        let Some(named) = named else {
            return Ok(SearchResults {
                hits: documents.take(MAX_HITS).map(by_name).collect(),
                sources: listing.sources,
                is_complete: true,
            });
        };
        let mut hits: Vec<_> = named
            .into_iter()
            .filter(is_in_time)
            .filter(|found| {
                let name = found.entry.path.name().to_lowercase();
                words.iter().all(|word| name.contains(word))
            })
            .map(by_name)
            .collect();
        let known: HashSet<_> = hits
            .iter()
            .map(|hit| (hit.found.source.clone(), hit.found.entry.path.clone()))
            .collect();
        let rest = documents
            .filter(|found| !known.contains(&(found.source.clone(), found.entry.path.clone())))
            .collect();
        let (texts, is_complete) = self.texts(caller, rest).await;
        let phrase = query.text.trim().to_lowercase();
        let by_content = off_thread(move || matching(&words, &phrase, texts)).await?;
        hits.extend(by_content);
        hits.truncate(MAX_HITS);
        Ok(SearchResults {
            hits,
            sources: listing.sources,
            is_complete,
        })
    }

    /// The parts of a person's documents that have the most to do with a question.
    pub async fn passages(&self, caller: &Caller, question: &str) -> DomainResult<Passages> {
        let filter = DocumentFilter {
            limit: MAX_READ,
            ..DocumentFilter::default()
        };
        let listing = self.library.documents(caller, None, &filter).await?;
        let mut words = words::telling_words(question);
        words.truncate(MAX_QUESTION_WORDS);
        let (texts, _) = if words.is_empty() {
            (Vec::new(), true)
        } else {
            self.texts(caller, listing.documents).await
        };
        Ok(Passages {
            passages: off_thread(move || best_passages(&words, &texts)).await?,
            sources: listing.sources,
        })
    }

    /// The text of every document that has some and could be read in time, in the same order, and
    /// whether that were all.
    async fn texts(
        &self,
        caller: &Caller,
        documents: Vec<Found>,
    ) -> (Vec<(Found, Arc<str>)>, bool) {
        let readable = documents
            .into_iter()
            .filter(|found| found.is_reachable && found.entry.size <= MAX_FILE_SIZE);
        let mut reads = Vec::new();
        for (position, found) in readable.enumerate() {
            reads.push(async move {
                let text = self.text(caller, &found).await;
                (position, found, text)
            });
        }
        let expected = reads.len();
        let mut read: Vec<_> = stream::iter(reads)
            .buffer_unordered(READS_AT_ONCE)
            .take_until(tokio::time::sleep(SEARCH_TIME))
            .collect()
            .await;
        let is_complete = read.len() == expected;
        read.sort_by_key(|(position, _, _)| *position);
        let texts = read.into_iter().filter_map(|(_, found, text)| match text {
            Ok(text) => (!text.is_empty()).then_some((found, text)),
            Err(error) => {
                tracing::debug!(source = %found.source, error = %error, "search.read.failed");
                None
            }
        });
        (texts.collect(), is_complete)
    }

    async fn text(&self, caller: &Caller, found: &Found) -> DomainResult<Arc<str>> {
        let key = TextKey {
            user_id: caller.user_id,
            source: found.source.clone(),
            path: found.entry.path.clone(),
            revision: found.entry.revision.clone(),
        };
        let known = |key: &TextKey| {
            let mut texts = self.texts.lock().unwrap_or_else(PoisonError::into_inner);
            texts.get(key)
        };
        if let Some(text) = known(&key) {
            return Ok(text);
        }
        let _turn = self.reads.acquire().await;
        // Another search may have read it while this waited.
        if let Some(text) = known(&key) {
            return Ok(text);
        }
        let mut file = self.library.read(caller, &key.source, &key.path).await?;
        let mut content = Vec::new();
        while let Some(chunk) = file.content.next().await {
            let chunk = chunk.map_err(|_| unavailable(key.source.as_str()))?;
            content.extend_from_slice(&chunk);
            // It may have grown since it was listed.
            if content.len() as u64 > MAX_FILE_SIZE {
                content.clear();
                break;
            }
        }
        let text = if content.is_empty() {
            String::new()
        } else {
            // A broken file has no text, today and in the next search.
            let read = self.reader.text(key.path.name(), content).await;
            read.unwrap_or_else(|error| {
                tracing::debug!(source = %key.source, error = %error, "search.text.failed");
                String::new()
            })
        };
        let text: Arc<str> = text.into();
        let mut texts = self.texts.lock().unwrap_or_else(PoisonError::into_inner);
        texts.insert(key, Arc::clone(&text));
        Ok(text)
    }
}

/// Runs work on up to a few hundred megabytes of text without holding up other requests.
async fn off_thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> DomainResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| DomainError::internal("search.match.stopped", error))
}

/// The documents whose text has every word, with the place of the phrase or else of the first word.
fn matching(words: &[String], phrase: &str, texts: Vec<(Found, Arc<str>)>) -> Vec<Hit> {
    let hits = texts.into_iter().filter_map(|(found, text)| {
        let lowercase = text.to_lowercase();
        if !words.iter().all(|word| lowercase.contains(word)) {
            return None;
        }
        let place = Some(phrase)
            .filter(|phrase| lowercase.contains(phrase))
            .and_then(|phrase| words::find(&text, phrase))
            .or_else(|| words::find(&text, words.first()?));
        Some(Hit {
            found,
            snippet: place.map(|place| words::snippet(&text, place)),
        })
    });
    hits.take(MAX_HITS).collect()
}

/// Rates every part of every text by the words it has. A word counts more the fewer documents have
/// it.
fn best_passages(words: &[String], texts: &[(Found, Arc<str>)]) -> Vec<Passage> {
    let mut counts = vec![0_u32; words.len()];
    for (found, text) in texts {
        let (text, path) = (
            text.to_lowercase(),
            found.entry.path.as_str().to_lowercase(),
        );
        for (word, count) in words.iter().zip(&mut counts) {
            *count += u32::from(text.contains(word) || path.contains(word));
        }
    }
    let total = f64::from(u32::try_from(texts.len()).unwrap_or(u32::MAX));
    let weights: Vec<_> = counts
        .into_iter()
        .map(|count| {
            let ratio = total / f64::from(count.max(1));
            (1.0 + ratio).ln()
        })
        .collect();
    let rate = |text: &str| -> f64 {
        let text = text.to_lowercase();
        let found = words
            .iter()
            .zip(&weights)
            .filter(|(word, _)| text.contains(*word));
        found.map(|(_, weight)| weight).sum()
    };

    let mut rated = Vec::new();
    for (file, (found, text)) in texts.iter().enumerate() {
        let name = rate(found.entry.path.as_str()) / 2.0;
        let mut parts: Vec<_> = words::chunks(text, PASSAGE_SIZE)
            .into_iter()
            .enumerate()
            .map(|(place, part)| (rate(part) + name, file, place, part))
            .filter(|(score, ..)| *score > 0.0)
            .collect();
        parts.sort_by(|one, other| other.0.total_cmp(&one.0));
        rated.extend(parts.into_iter().take(MAX_PASSAGES_PER_FILE));
    }
    rated.sort_by(|one, other| other.0.total_cmp(&one.0));
    rated.truncate(MAX_PASSAGES);
    rated.sort_by_key(|(_, file, place, _)| (*file, *place));
    rated
        .into_iter()
        .map(|(_, file, _, part)| Passage {
            found: texts[file].0.clone(),
            text: part.to_owned(),
        })
        .collect()
}
