//! The failures every [`Source`](crate::Source) reports the same way, so the services can tell them
//! apart by code.

use crate::domains::library::entities::DocumentPath;
use crate::shared::errors::DomainError;

/// The file no longer has the revision the caller last saw.
pub const CHANGED: &str = "ENTRY_CHANGED";
/// Something with this name is already there.
pub const EXISTS: &str = "ENTRY_EXISTS";
/// Someone else holds a lock on the file.
pub const LOCKED: &str = "ENTRY_LOCKED";
/// The source does not answer.
pub const UNAVAILABLE: &str = "SOURCE_UNAVAILABLE";
/// The source no longer accepts the stored sign-in.
pub const SIGN_IN_EXPIRED: &str = "SOURCE_SIGN_IN_EXPIRED";

pub fn changed(path: &DocumentPath) -> DomainError {
    DomainError::business_rule(
        format!("'{path}' has changed since you last read it."),
        CHANGED,
    )
}

pub fn exists(path: &DocumentPath) -> DomainError {
    DomainError::business_rule(format!("'{path}' already exists."), EXISTS)
}

pub fn locked(path: &DocumentPath) -> DomainError {
    DomainError::business_rule(format!("'{path}' is locked by someone else."), LOCKED)
}

pub fn missing(path: &DocumentPath) -> DomainError {
    DomainError::not_found("Entry", path.as_str())
}

pub fn read_only(source: &str) -> DomainError {
    DomainError::forbidden(format!("'{source}' is read only."))
}

pub fn unavailable(source: &str) -> DomainError {
    DomainError::unavailable(
        format!("'{source}' does not answer right now."),
        UNAVAILABLE,
    )
}

pub fn sign_in_expired(source: &str) -> DomainError {
    DomainError::unavailable(
        format!("'{source}' no longer accepts the stored sign-in. Connect it again."),
        SIGN_IN_EXPIRED,
    )
}
