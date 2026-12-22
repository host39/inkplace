use crate::shared::errors::DomainResult;

/// Seals secrets for storage or for a round trip through a browser.
///
/// `context` names what the value is and whom it belongs to. A value only opens under the context
/// it was sealed with, so it cannot be moved to another row, person or purpose.
pub trait SecretCipher: Send + Sync {
    fn seal(&self, plain: &[u8], context: &str) -> DomainResult<Vec<u8>>;

    /// `None` when the value was changed, sealed for something else, or sealed with another key.
    fn open(&self, sealed: &[u8], context: &str) -> Option<Vec<u8>>;
}
