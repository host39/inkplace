//! Finds documents by what is written in them, for people and for the assistant.
//!
//! Nothing that is read here is stored: text stays in memory for a while and is gone after a
//! restart. Files that are encrypted end to end never get here.

mod search_service;
mod text_cache;
mod words;

use async_trait::async_trait;

pub use crate::domains::search::search_service::{
    Hit, Passage, Passages, SearchQuery, SearchResults, SearchService,
};
pub use crate::domains::search::words::Snippet;
use crate::shared::errors::DomainResult;

/// Reads the text out of office files.
#[async_trait]
pub trait TextReader: Send + Sync {
    /// The words of the file, paragraphs and cells apart. `name` tells the format. Empty when the
    /// format is one it cannot read.
    async fn text(&self, name: &str, content: Vec<u8>) -> DomainResult<String>;
}

#[cfg(test)]
mod tests;
