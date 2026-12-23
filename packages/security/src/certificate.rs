use std::time::{Duration, SystemTime};

use sha2::{Digest, Sha256};
use x509_parser::pem::Pem;

/// What people check a certificate by.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CertificateInfo {
    pub subject: String,
    pub issuer: String,
    /// SHA-256 in pairs of hexadecimal digits, the way browsers and `openssl` show it.
    pub fingerprint: String,
    pub expires_at: SystemTime,
}

/// The certificates in `pem`. Leaves out what cannot be read.
pub fn describe_certificates(pem: &[u8]) -> Vec<CertificateInfo> {
    Pem::iter_from_buffer(pem)
        .filter_map(|pem| {
            let pem = pem.ok()?;
            let certificate = pem.parse_x509().ok()?;
            let digest = Sha256::digest(&pem.contents);
            let pairs: Vec<_> = digest.iter().map(|byte| format!("{byte:02X}")).collect();
            let expires = certificate.validity().not_after.timestamp();
            Some(CertificateInfo {
                subject: certificate.subject().to_string(),
                issuer: certificate.issuer().to_string(),
                fingerprint: pairs.join(":"),
                expires_at: SystemTime::UNIX_EPOCH
                    + Duration::from_secs(u64::try_from(expires).unwrap_or_default()),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use rcgen::{CertificateParams, DnType, KeyPair};

    use super::*;

    #[test]
    fn tells_who_issued_a_certificate_and_when_it_ends() {
        let key = KeyPair::generate().expect("key");
        let mut params = CertificateParams::new(vec!["cloud.lan".to_owned()]).expect("params");
        params
            .distinguished_name
            .push(DnType::CommonName, "Home CA");
        params.not_after = rcgen::date_time_ymd(2030, 1, 2);
        let certificate = params.self_signed(&key).expect("certificate");
        let pem = format!("{}garbage\n{}", certificate.pem(), certificate.pem());
        let found = describe_certificates(pem.as_bytes());
        assert_eq!(found.len(), 2);
        assert!(
            found[0].issuer.contains("CN=Home CA"),
            "{}",
            found[0].issuer
        );
        assert_eq!(found[0].fingerprint.len(), 32 * 3 - 1);
        assert_eq!(
            found[0].expires_at,
            SystemTime::UNIX_EPOCH + Duration::from_secs(1_893_542_400)
        );
        assert!(describe_certificates(b"hush").is_empty());
    }
}
