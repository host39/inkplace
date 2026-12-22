use std::fmt;

use aes_gcm::aead::{Aead, KeyInit, Payload};
use aes_gcm::{Aes256Gcm, Nonce};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use inkspace_core::{DomainError, DomainResult, SecretCipher};

/// The first byte of every sealed value, so another algorithm can follow.
const FORMAT: u8 = 1;
const NONCE_LENGTH: usize = 12;

/// AES-256-GCM. A sealed value is the format, a random nonce, and the ciphertext with its tag. The
/// context is authenticated with it.
#[derive(Clone)]
pub struct AesCipher(Aes256Gcm);

/// Why a key was refused. Never contains the key.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("security.key.invalid: expected 32 bytes in base64")]
pub struct KeyError;

impl AesCipher {
    /// Reads a key of 32 bytes in base64, as `openssl rand -base64 32` prints it.
    pub fn parse(key: &str) -> Result<Self, KeyError> {
        let bytes = BASE64_STANDARD.decode(key.trim()).map_err(|_| KeyError)?;
        Aes256Gcm::new_from_slice(&bytes)
            .map(Self)
            .map_err(|_| KeyError)
    }
}

impl fmt::Debug for AesCipher {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("AesCipher").finish_non_exhaustive()
    }
}

impl SecretCipher for AesCipher {
    fn seal(&self, plain: &[u8], context: &str) -> DomainResult<Vec<u8>> {
        let mut nonce = [0; NONCE_LENGTH];
        getrandom::fill(&mut nonce)
            .map_err(|error| DomainError::internal("security.seal.random", error))?;
        let payload = Payload {
            msg: plain,
            aad: context.as_bytes(),
        };
        let ciphertext = self
            .0
            .encrypt(&Nonce::from(nonce), payload)
            .map_err(|error| DomainError::internal("security.seal.failed", error))?;
        Ok([&[FORMAT][..], &nonce, &ciphertext].concat())
    }

    fn open(&self, sealed: &[u8], context: &str) -> Option<Vec<u8>> {
        let (nonce, ciphertext) = sealed
            .strip_prefix(&[FORMAT])?
            .split_first_chunk::<NONCE_LENGTH>()?;
        let payload = Payload {
            msg: ciphertext,
            aad: context.as_bytes(),
        };
        self.0.decrypt(&Nonce::from(*nonce), payload).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cipher(byte: u8) -> AesCipher {
        AesCipher::parse(&BASE64_STANDARD.encode([byte; 32])).expect("key")
    }

    #[test]
    fn opens_only_with_the_same_key_and_context() {
        let sealed = cipher(1).seal(b"secret", "row:1").expect("sealed");
        assert_eq!(
            cipher(1).open(&sealed, "row:1").as_deref(),
            Some(&b"secret"[..])
        );
        assert_eq!(cipher(1).open(&sealed, "row:2"), None);
        assert_eq!(cipher(2).open(&sealed, "row:1"), None);
        assert_ne!(cipher(1).seal(b"secret", "row:1").expect("sealed"), sealed);
    }

    #[test]
    fn refuses_changed_and_short_values() {
        let sealed = cipher(1).seal(b"secret", "row:1").expect("sealed");
        for index in 0..sealed.len() {
            let mut changed = sealed.clone();
            changed[index] ^= 1;
            assert_eq!(cipher(1).open(&changed, "row:1"), None);
            assert_eq!(cipher(1).open(&sealed[..index], "row:1"), None);
        }
    }

    #[test]
    fn refuses_keys_of_another_length() {
        for key in ["", "not base64!", &BASE64_STANDARD.encode([1; 16])] {
            assert_eq!(AesCipher::parse(key).err(), Some(KeyError));
        }
    }
}
