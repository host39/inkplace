use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use reqwest::redirect::Policy;
use reqwest::{Client, Url};
use rustls::pki_types::CertificateDer;
use rustls::pki_types::pem::PemObject;

use crate::trust::tls_config;

const CONNECT_TIME: Duration = Duration::from_secs(10);
/// The longest wait for the next bytes.
const READ_TIME: Duration = Duration::from_secs(60);

#[derive(Debug, thiserror::Error)]
pub enum ClientError {
    #[error("security.client.certificate: {0}")]
    Certificate(String),
    #[error("security.client.address: {0} is not a server address")]
    Address(String),
    #[error("security.client.failed: {0}")]
    Client(#[from] reqwest::Error),
}

/// A client for the server at `url`.
///
/// It follows no redirects, uses no proxy, and never connects to link-local addresses, where cloud
/// providers offer their credentials. `certificate` (PEM) is trusted for this server in addition
/// to the authorities of the system: an authority, or exactly the certificate the server shows.
pub fn http_client(url: &str, certificate: Option<&[u8]>) -> Result<Client, ClientError> {
    let parsed = Url::parse(url).map_err(|_| ClientError::Address(url.to_owned()))?;
    let is_http = matches!(parsed.scheme(), "http" | "https");
    let address = parsed
        .host_str()
        .map(|host| host.trim_matches(['[', ']']).parse::<IpAddr>());
    if !is_http || address.is_none_or(|ip| ip.is_ok_and(is_forbidden)) {
        return Err(ClientError::Address(url.to_owned()));
    }
    let certificates = certificate
        .map(|pem| {
            CertificateDer::pem_slice_iter(pem)
                .collect::<Result<Vec<_>, _>>()
                .ok()
                .filter(|found| !found.is_empty())
                .ok_or_else(|| ClientError::Certificate("no certificate in the file".to_owned()))
        })
        .transpose()?
        .unwrap_or_default();
    let tls = tls_config(certificates).map_err(ClientError::Certificate)?;
    Ok(Client::builder()
        .tls_backend_preconfigured(tls)
        .redirect(Policy::none())
        .no_proxy()
        .dns_resolver(Arc::new(PublicOrLocal))
        .connect_timeout(CONNECT_TIME)
        .read_timeout(READ_TIME)
        .user_agent("Inkspace")
        .build()?)
}

/// The resolver of the system without the addresses in [`is_forbidden`].
struct PublicOrLocal;

impl Resolve for PublicOrLocal {
    fn resolve(&self, name: Name) -> Resolving {
        Box::pin(async move {
            let found: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0))
                .await?
                .filter(|address| !is_forbidden(address.ip()))
                .collect();
            if found.is_empty() {
                return Err(io::Error::new(io::ErrorKind::NotFound, "no usable address").into());
            }
            Ok(Box::new(found.into_iter()) as Addrs)
        })
    }
}

fn is_forbidden(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(ip) => {
            ip.is_link_local() || ip.is_unspecified() || ip.is_multicast() || ip.is_broadcast()
        }
        IpAddr::V6(ip) => {
            ip.is_unicast_link_local()
                || ip.is_unspecified()
                || ip.is_multicast()
                // The metadata service of AWS.
                || ip.segments() == [0xfd00, 0xec2, 0, 0, 0, 0, 0, 0x254]
        }
    }
}

#[cfg(test)]
mod tests {
    use rcgen::{CertificateParams, KeyPair};
    use rustls::pki_types::PrivatePkcs8KeyDer;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;

    use super::*;

    fn self_signed() -> (String, rustls::ServerConfig) {
        let key = KeyPair::generate().expect("key");
        let certificate = CertificateParams::new(vec!["localhost".to_owned()])
            .expect("params")
            .self_signed(&key)
            .expect("certificate");
        let config = rustls::ServerConfig::builder_with_provider(Arc::new(
            rustls::crypto::aws_lc_rs::default_provider(),
        ))
        .with_safe_default_protocol_versions()
        .expect("versions")
        .with_no_client_auth()
        .with_single_cert(
            vec![certificate.der().clone()],
            PrivatePkcs8KeyDer::from(key.serialize_der()).into(),
        )
        .expect("config");
        (certificate.pem(), config)
    }

    /// Answers every request with 200 and returns its address.
    async fn serve(config: rustls::ServerConfig) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("listener");
        let port = listener.local_addr().expect("address").port();
        let acceptor = TlsAcceptor::from(Arc::new(config));
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                if let Ok(mut stream) = acceptor.accept(stream).await {
                    let _ = stream.read(&mut [0; 1024]).await;
                    let _ = stream
                        .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
                        .await;
                    let _ = stream.shutdown().await;
                }
            }
        });
        format!("https://localhost:{port}")
    }

    #[tokio::test]
    async fn trusts_a_self_signed_certificate_only_when_told_to() {
        let (pem, config) = self_signed();
        let url = serve(config).await;
        let get = async |certificate: Option<&[u8]>| {
            let client = http_client(&url, certificate).expect("client");
            client.get(&url).send().await.is_ok()
        };
        assert!(get(Some(pem.as_bytes())).await);
        assert!(!get(None).await);
        let (other, _) = self_signed();
        assert!(!get(Some(other.as_bytes())).await);
    }

    #[test]
    fn refuses_addresses_that_are_no_servers() {
        for url in [
            "http://169.254.169.254/",
            "http://[fe80::1]/",
            "http://[::ffff:169.254.169.254]/",
            "http://[fd00:ec2::254]/",
            "http://0.0.0.0/",
            "ftp://example.com",
            "file:///etc/passwd",
            "example.com",
        ] {
            assert!(http_client(url, None).is_err(), "{url}");
        }
        assert!(http_client("http://192.168.1.5:8080/cloud", None).is_ok());
        assert!(http_client("https://example.com", Some(b"no certificate")).is_err());
    }
}
