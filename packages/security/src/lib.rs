//! Seals the credentials of other servers (`SecretCipher` of the core), and builds the HTTP
//! clients that talk to them.

mod certificate;
mod cipher;
mod client;
mod trust;

pub use crate::certificate::{CertificateInfo, describe_certificates};
pub use crate::cipher::{AesCipher, KeyError};
pub use crate::client::{ClientError, http_client};
