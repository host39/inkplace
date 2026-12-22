use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aws_lc_rs::rsa::PublicKeyComponents;
use aws_lc_rs::signature::RSA_PKCS1_2048_8192_SHA256;
use base64::Engine;
use base64::prelude::BASE64_STANDARD;

/// The WOPI rules refuse requests that are older.
const MAX_AGE: Duration = Duration::from_secs(20 * 60);
/// The time stamps count steps of 100 nanoseconds since the year 1.
const TICKS_PER_SECOND: u64 = 10_000_000;
const UNIX_EPOCH_TICKS: u64 = 621_355_968_000_000_000;

/// The headers that show a request comes from the editor.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Proof {
    /// `X-WOPI-TimeStamp`.
    pub time_stamp: String,
    /// `X-WOPI-Proof`.
    pub current: String,
    /// `X-WOPI-ProofOld`.
    pub old: String,
}

#[derive(Debug)]
pub struct PublicKey(PublicKeyComponents<Vec<u8>>);

impl PublicKey {
    /// `None` for empty attributes, which stand for no key.
    pub fn parse(modulus: &str, exponent: &str) -> Option<Self> {
        let decode = |text: &str| {
            let bytes = BASE64_STANDARD.decode(text).ok()?;
            let start = bytes.iter().position(|byte| *byte != 0)?;
            Some(bytes[start..].to_vec())
        };
        Some(Self(PublicKeyComponents {
            n: decode(modulus)?,
            e: decode(exponent)?,
        }))
    }

    fn signed(&self, message: &[u8], signature: &str) -> bool {
        BASE64_STANDARD.decode(signature).is_ok_and(|signature| {
            self.0
                .verify(&RSA_PKCS1_2048_8192_SHA256, message, &signature)
                .is_ok()
        })
    }
}

impl Proof {
    /// Whether one of `keys` (the current one first) signed this request, and recently.
    pub fn is_valid(&self, keys: &[PublicKey], token: &str, url: &str) -> bool {
        let Ok(ticks) = self.time_stamp.parse::<u64>() else {
            return false;
        };
        if !is_recent(ticks) {
            return false;
        }
        let message = message(token, url, ticks);
        // While the editor changes its key, either side may still know only the old one.
        keys.iter().any(|key| key.signed(&message, &self.current))
            || keys
                .first()
                .is_some_and(|key| key.signed(&message, &self.old))
    }
}

/// Every part with its length in front.
fn message(token: &str, url: &str, ticks: u64) -> Vec<u8> {
    let url = url.to_uppercase();
    let parts: [&[u8]; 3] = [token.as_bytes(), url.as_bytes(), &ticks.to_be_bytes()];
    let mut message = Vec::new();
    for part in parts {
        let length = u32::try_from(part.len()).unwrap_or(u32::MAX);
        message.extend_from_slice(&length.to_be_bytes());
        message.extend_from_slice(part);
    }
    message
}

fn is_recent(ticks: u64) -> bool {
    let sent =
        UNIX_EPOCH + Duration::from_secs(ticks.saturating_sub(UNIX_EPOCH_TICKS) / TICKS_PER_SECOND);
    let now = SystemTime::now();
    sent + MAX_AGE >= now && sent <= now + MAX_AGE
}

#[cfg(test)]
mod tests {
    use aws_lc_rs::rand::SystemRandom;
    use aws_lc_rs::rsa::{KeyPair, KeySize};
    use aws_lc_rs::signature::{KeyPair as _, RSA_PKCS1_SHA256};

    use super::*;

    const URL: &str = "http://ink/wopi/files/1?access_token=t";

    fn key() -> (KeyPair, PublicKey) {
        let pair = KeyPair::generate(KeySize::Rsa2048).expect("key");
        let encode = |bytes: &[u8]| BASE64_STANDARD.encode(bytes);
        let public = pair.public_key();
        let key = PublicKey::parse(
            &encode(public.modulus().big_endian_without_leading_zero()),
            &encode(public.exponent().big_endian_without_leading_zero()),
        );
        (pair, key.expect("public key"))
    }

    fn sign(pair: &KeyPair, ticks: u64) -> String {
        let mut signature = vec![0; pair.public_modulus_len()];
        pair.sign(
            &RSA_PKCS1_SHA256,
            &SystemRandom::new(),
            &message("t", URL, ticks),
            &mut signature,
        )
        .expect("signature");
        BASE64_STANDARD.encode(signature)
    }

    fn ticks(ago: Duration) -> u64 {
        let sent = SystemTime::now() - ago;
        let since = sent.duration_since(UNIX_EPOCH).expect("after 1970");
        UNIX_EPOCH_TICKS + since.as_secs() * TICKS_PER_SECOND
    }

    #[test]
    fn accepts_the_editor_and_nobody_else() {
        let (pair, public) = key();
        let (old_pair, old_public) = key();
        let now = ticks(Duration::ZERO);
        let proof = |current: String, old: String| Proof {
            time_stamp: now.to_string(),
            current,
            old,
        };
        let good = proof(sign(&pair, now), String::new());
        let keys = [public, old_public];
        assert!(good.is_valid(&keys, "t", URL));
        assert!(!good.is_valid(&keys, "other", URL));
        assert!(!good.is_valid(&keys, "t", "http://ink/wopi/files/2?access_token=t"));
        assert!(!good.is_valid(&keys[1..], "t", URL));
        assert!(!Proof::default().is_valid(&keys, "t", URL));

        // The editor has not changed its key yet, or Inkspace has not noticed.
        assert!(proof(sign(&old_pair, now), String::new()).is_valid(&keys, "t", URL));
        assert!(proof(String::new(), sign(&pair, now)).is_valid(&keys, "t", URL));
    }

    #[test]
    fn refuses_a_replay() {
        let (pair, public) = key();
        let old = ticks(Duration::from_secs(21 * 60));
        let proof = Proof {
            time_stamp: old.to_string(),
            current: sign(&pair, old),
            old: String::new(),
        };
        assert!(!proof.is_valid(&[public], "t", URL));
    }
}
