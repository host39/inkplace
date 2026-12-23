//! Certificates that this device does not know and a person can decide to trust.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::Url;
use x509_parser::prelude::{FromDer, X509Certificate, X509Name};

use crate::address;

/// A certificate that a person trusts for one host, and for nothing else.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Trusted {
    /// The host, with the port when it is not the usual one.
    pub host: String,
    /// The certificate itself (DER, Base64).
    pub certificate: String,
}

/// A certificate in words for people.
#[derive(Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub host: String,
    pub issued_by: String,
    /// Seconds since 1970.
    pub valid_until: i64,
    pub fingerprint: String,
    /// It ended or has not begun, so it cannot be trusted.
    pub is_out_of_date: bool,
}

/// A connection that failed because of a certificate.
#[derive(Clone, Debug)]
pub struct Refused {
    pub host: String,
    pub certificate: Vec<u8>,
}

impl Refused {
    pub fn new(url: &Url, certificate: Vec<u8>) -> Self {
        Self {
            host: address::host(url),
            certificate,
        }
    }

    pub fn trusted(&self) -> Trusted {
        Trusted {
            host: self.host.clone(),
            certificate: STANDARD.encode(&self.certificate),
        }
    }
}

impl Trusted {
    /// Nothing when the settings file was damaged.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        STANDARD.decode(&self.certificate).ok()
    }

    pub fn details(&self) -> Option<Details> {
        details(&self.host, &self.bytes()?)
    }
}

fn name(name: &X509Name<'_>) -> String {
    name.iter_common_name()
        .chain(name.iter_organization())
        .find_map(|part| part.as_str().ok())
        .map_or_else(|| name.to_string(), str::to_owned)
}

pub fn details(host: &str, certificate: &[u8]) -> Option<Details> {
    let (_, parsed) = X509Certificate::from_der(certificate).ok()?;
    let issued_by = if parsed.issuer() == parsed.subject() {
        "Self-Signed".to_owned()
    } else {
        name(parsed.issuer())
    };
    let fingerprint: Vec<String> = Sha256::digest(certificate)
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect();
    Some(Details {
        host: host.to_owned(),
        issued_by,
        valid_until: parsed.validity().not_after.timestamp(),
        fingerprint: fingerprint.join(":"),
        is_out_of_date: !parsed.validity().is_valid(),
    })
}

#[cfg(test)]
pub mod tests {
    use rcgen::{CertificateParams, DnType, KeyPair, date_time_ymd};

    use super::*;

    /// A certificate that signed itself and ends in `year`.
    pub fn certificate(year: i32) -> Vec<u8> {
        let mut params = CertificateParams::new(vec!["office.lan".to_owned()]).expect("a name");
        params
            .distinguished_name
            .push(DnType::CommonName, "office.lan");
        params.not_before = date_time_ymd(2020, 1, 1);
        params.not_after = date_time_ymd(year, 1, 1);
        let key = KeyPair::generate().expect("a key");
        params
            .self_signed(&key)
            .expect("a certificate")
            .der()
            .to_vec()
    }

    #[test]
    fn describes_a_certificate() {
        let der = certificate(2099);
        let shown = details("office.lan", &der).expect("a certificate");
        assert_eq!(shown.issued_by, "Self-Signed");
        assert_eq!(shown.valid_until, 4_070_908_800);
        assert_eq!(shown.fingerprint.len(), 32 * 3 - 1);
        assert!(!shown.is_out_of_date);
        assert_eq!(details("office.lan", b"nonsense"), None);
    }

    #[test]
    fn notices_a_certificate_that_ended() {
        let shown = details("office.lan", &certificate(2021)).expect("a certificate");
        assert!(shown.is_out_of_date);
    }

    #[test]
    fn keeps_the_bytes() {
        let url = Url::parse("https://office.lan:8443/a").expect("an address");
        let refused = Refused::new(&url, certificate(2099));
        let trusted = refused.trusted();
        assert_eq!(trusted.host, "office.lan:8443");
        assert_eq!(trusted.bytes(), Some(refused.certificate));
    }
}
