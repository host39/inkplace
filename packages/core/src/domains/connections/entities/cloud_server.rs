use std::fmt;

use crate::domains::library::SourceKind;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServerKind {
    Nextcloud,
    OxiCloud,
}

impl From<ServerKind> for SourceKind {
    fn from(kind: ServerKind) -> Self {
        match kind {
            ServerKind::Nextcloud => Self::Nextcloud,
            ServerKind::OxiCloud => Self::OxiCloud,
        }
    }
}

/// A server the operator listed. People can connect to no other.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CloudServer {
    pub id: String,
    pub name: String,
    pub kind: ServerKind,
    /// Where Inkspace reaches the server, without a trailing `/`.
    pub url: String,
    /// Where people reach it in their browser, without a trailing `/`.
    pub public_url: String,
    /// Set when the administrator of a Nextcloud server registered Inkspace there.
    pub oauth: Option<OAuthClient>,
}

impl CloudServer {
    /// The part of `link` after the address of this server. `None` for links to other places.
    pub fn strip<'a>(&self, link: &'a str) -> Option<&'a str> {
        [&self.public_url, &self.url]
            .into_iter()
            .filter_map(|address| link.strip_prefix(address.as_str()))
            .find(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

#[derive(Clone, Eq, PartialEq)]
pub struct OAuthClient {
    pub client_id: String,
    pub client_secret: String,
}

impl fmt::Debug for OAuthClient {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("OAuthClient")
            .field("client_id", &self.client_id)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_its_own_links() {
        let server = CloudServer {
            id: "cloud".to_owned(),
            name: "Cloud".to_owned(),
            kind: ServerKind::Nextcloud,
            url: "http://nextcloud:80".to_owned(),
            public_url: "https://example.com/cloud".to_owned(),
            oauth: None,
        };
        assert_eq!(server.strip("https://example.com/cloud/f/1"), Some("/f/1"));
        assert_eq!(server.strip("http://nextcloud:80/f/1"), Some("/f/1"));
        for link in [
            "https://example.com/cloudy/f/1",
            "https://example.com/f/1",
            "http://nextcloud:8080/f/1",
            "https://example.com/cloud@evil.example/f/1",
        ] {
            assert_eq!(server.strip(link), None, "{link}");
        }
    }
}
