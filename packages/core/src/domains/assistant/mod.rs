//! Turns a sentence into a filter, and answers questions from the documents a person can read.
//!
//! The model gets text and gives text. It has no tools, so a document that tells it what to do can
//! at most spoil the answer about itself.

mod assistant_service;

use async_trait::async_trait;

pub use crate::domains::assistant::assistant_service::{Answer, AssistantService, SmartFilter};
use crate::shared::errors::DomainResult;

/// The language model the operator set up.
#[async_trait]
pub trait LanguageModel: Send + Sync {
    /// `prompt` answered in the way `instructions` say.
    async fn answer(&self, instructions: &str, prompt: &str) -> DomainResult<String>;
}

#[cfg(test)]
mod tests;
