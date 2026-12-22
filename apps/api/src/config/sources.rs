//! The sources file (`SOURCES_FILE`, TOML). See `docs/sources.md`.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use inkspace_core::{CloudServer, OAuthClient, ServerKind, SourceId};
use inkspace_storage::Folder;
use serde::Deserialize;

/// The folders of this server and the other servers that people can use.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Sources {
    pub folders: Vec<Folder>,
    pub servers: Vec<CloudEntry>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CloudEntry {
    pub server: CloudServer,
    /// PEM.
    pub certificate: Option<Vec<u8>>,
}

#[derive(Debug, thiserror::Error)]
pub enum SourcesError {
    #[error("api.sources.unreadable {path}: {source}")]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("api.sources.invalid {0}")]
    Parse(#[from] toml::de::Error),
    #[error("api.sources.invalid '{id}': {reason}")]
    Entry { id: String, reason: String },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SourcesFile {
    #[serde(default, rename = "folder")]
    folders: Vec<FolderEntry>,
    #[serde(default, rename = "server")]
    servers: Vec<ServerEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FolderEntry {
    id: String,
    name: String,
    path: PathBuf,
    #[serde(default)]
    access: Access,
    #[serde(default)]
    audience: Audience,
}

#[derive(Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Access {
    #[default]
    ReadOnly,
    ReadWrite,
}

#[derive(Default, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Audience {
    #[default]
    Administrators,
    Everyone,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ServerEntry {
    id: String,
    name: String,
    kind: Kind,
    url: String,
    public_url: Option<String>,
    ca_certificate: Option<PathBuf>,
    oauth: Option<OAuthEntry>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Nextcloud,
    OxiCloud,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OAuthEntry {
    client_id: String,
    client_secret_file: PathBuf,
}

impl Sources {
    pub fn read(path: &Path) -> Result<Self, SourcesError> {
        Self::parse(&String::from_utf8_lossy(&read(path)?))
    }

    /// Reads the files that the text names, too.
    pub fn parse(text: &str) -> Result<Self, SourcesError> {
        let file: SourcesFile = toml::from_str(text)?;
        let mut ids = HashSet::from([SourceId::my_files()]);
        let mut check = |id: &str| {
            let invalid = |reason: &str| SourcesError::Entry {
                id: id.to_owned(),
                reason: reason.to_owned(),
            };
            let parsed = SourceId::parse(id).map_err(|error| invalid(&error.to_string()))?;
            if parsed.as_connection().is_some() || !ids.insert(parsed.clone()) {
                return Err(invalid("the id is taken"));
            }
            Ok(parsed)
        };

        let mut folders = Vec::new();
        for entry in file.folders {
            let id = check(&entry.id)?;
            if !entry.path.is_absolute() {
                return Err(SourcesError::Entry {
                    id: entry.id,
                    reason: "path must be absolute".to_owned(),
                });
            }
            folders.push(Folder {
                id,
                name: entry.name,
                path: entry.path,
                is_writable: entry.access == Access::ReadWrite,
                is_for_everyone: entry.audience == Audience::Everyone,
            });
        }
        let mut servers = Vec::new();
        for entry in file.servers {
            check(&entry.id)?;
            servers.push(cloud_entry(entry)?);
        }
        Ok(Self { folders, servers })
    }
}

fn cloud_entry(entry: ServerEntry) -> Result<CloudEntry, SourcesError> {
    let invalid = |reason: &str| SourcesError::Entry {
        id: entry.id.clone(),
        reason: reason.to_owned(),
    };
    let kind = match entry.kind {
        Kind::Nextcloud => ServerKind::Nextcloud,
        Kind::OxiCloud => ServerKind::OxiCloud,
    };
    let address = |url: &str| {
        base_url(url).ok_or_else(|| invalid("url must be http(s)://host with an optional path"))
    };
    let oauth = match entry.oauth {
        Some(_) if kind == ServerKind::OxiCloud => {
            return Err(invalid("OxiCloud has no OAuth2 clients"));
        }
        Some(oauth) => {
            let secret = read(&oauth.client_secret_file)?;
            Some(OAuthClient {
                client_id: oauth.client_id,
                client_secret: String::from_utf8_lossy(&secret).trim().to_owned(),
            })
        }
        None => None,
    };
    let url = address(&entry.url)?;
    let public_url = match &entry.public_url {
        Some(public_url) => address(public_url)?,
        None => url.clone(),
    };
    Ok(CloudEntry {
        certificate: entry.ca_certificate.as_deref().map(read).transpose()?,
        server: CloudServer {
            id: entry.id.clone(),
            name: entry.name,
            kind,
            url,
            public_url,
            oauth,
        },
    })
}

/// The address without a trailing `/`, written the way browsers write it.
pub fn base_url(text: &str) -> Option<String> {
    let url = url::Url::parse(text).ok()?;
    let is_plain = matches!(url.scheme(), "http" | "https")
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none();
    is_plain.then(|| url.as_str().trim_end_matches('/').to_owned())
}

fn read(path: &Path) -> Result<Vec<u8>, SourcesError> {
    std::fs::read(path).map_err(|source| SourcesError::Read {
        path: path.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_are_read_only_and_for_administrators_unless_stated() {
        let sources = Sources::parse(
            r#"
            [[folder]]
            id = "archive"
            name = "Archive"
            path = "/srv/archive"

            [[folder]]
            id = "team"
            name = "Team"
            path = "/srv/team"
            access = "read_write"
            audience = "everyone"
            "#,
        )
        .expect("valid");
        let [archive, team] = &sources.folders[..] else {
            panic!("two folders");
        };
        assert!(!archive.is_writable && !archive.is_for_everyone);
        assert!(team.is_writable && team.is_for_everyone);
    }

    #[test]
    fn reads_servers_with_their_files() {
        let folder = tempfile::tempdir().expect("folder");
        let secret = folder.path().join("secret");
        std::fs::write(&secret, "hush\n").expect("file");
        let sources = Sources::parse(&format!(
            r#"
            [[server]]
            id = "cloud"
            name = "Cloud"
            kind = "nextcloud"
            url = "http://nextcloud:80/"
            public_url = "https://Cloud.example.com/nc/"
            ca_certificate = {secret:?}
            oauth = {{ client_id = "ink", client_secret_file = {secret:?} }}

            [[server]]
            id = "drive"
            name = "Drive"
            kind = "oxicloud"
            url = "https://drive.example.com"
            "#
        ))
        .expect("valid");
        let [cloud, drive] = &sources.servers[..] else {
            panic!("two servers");
        };
        assert_eq!(cloud.server.url, "http://nextcloud");
        assert_eq!(cloud.server.public_url, "https://cloud.example.com/nc");
        assert_eq!(cloud.certificate.as_deref(), Some(&b"hush\n"[..]));
        let oauth = cloud.server.oauth.as_ref().expect("client");
        assert_eq!(oauth.client_secret, "hush");
        assert_eq!(drive.server.public_url, "https://drive.example.com");
        assert!(!format!("{sources:?}").contains("client_secret: \"hush"));
    }

    #[test]
    fn refuses_mistakes_instead_of_guessing() {
        let folder = |id: &str, extra: &str| {
            format!("[[folder]]\nid = \"{id}\"\nname = \"A\"\npath = \"/a\"\n{extra}\n")
        };
        let server = |url: &str, extra: &str| {
            format!(
                "[[server]]\nid = \"a\"\nname = \"A\"\nkind = \"oxicloud\"\nurl = \"{url}\"\n{extra}\n"
            )
        };
        for text in [
            folder("a", "acces = \"read_write\""),
            folder("a", "access = \"write\""),
            folder("my-files", ""),
            folder("6b1a8c5e-6c0b-4b3f-9f0e-0a4c3c1f7f11", ""),
            folder("A b", ""),
            folder("a", "") + &folder("a", ""),
            folder("a", "") + &server("https://a.example", ""),
            "[[folder]]\nid = \"a\"\nname = \"A\"\npath = \"a\"".to_owned(),
            server("a.example", ""),
            server("ftp://a.example", ""),
            server("https://me:pw@a.example", ""),
            server("https://a.example?b", ""),
            server("https://a.example", "ca_certificate = \"/nowhere\""),
            server(
                "https://a.example",
                "oauth = { client_id = \"a\", client_secret_file = \"/dev/null\" }",
            ),
        ] {
            assert!(Sources::parse(&text).is_err(), "{text}");
        }
    }
}
