use std::fmt;

use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};

const MAX_LENGTH: usize = 64;

/// Names a source in addresses: `my-files`, the id of a folder in the sources file, or the id of a
/// connection.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SourceId(String);

impl SourceId {
    pub fn parse(text: &str) -> DomainResult<Self> {
        let valid = !text.is_empty()
            && text.len() <= MAX_LENGTH
            && text
                .bytes()
                .all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'));
        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(DomainError::validation(
                "A source is named with lowercase letters, digits and '-'.",
            )
            .with_field("source"))
        }
    }

    /// The files a person keeps on the service.
    pub fn my_files() -> Self {
        Self("my-files".to_owned())
    }

    pub fn connection(id: Uuid) -> Self {
        Self(id.to_string())
    }

    /// The connection this names, if it names one.
    pub fn as_connection(&self) -> Option<Uuid> {
        Uuid::try_parse(&self.0).ok()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceKind {
    /// Files a person uploaded to the service.
    MyFiles,
    /// A folder of the server that the operator listed.
    Folder,
    Nextcloud,
    OxiCloud,
}

impl SourceKind {
    /// Whether the files are on another server than Inkspace.
    pub fn is_remote(self) -> bool {
        matches!(self, Self::Nextcloud | Self::OxiCloud)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceInfo {
    pub id: SourceId,
    pub name: String,
    pub kind: SourceKind,
    /// Whose account it is on another server.
    pub account: Option<String>,
    /// Where it is, for people: the address of a server, or a folder for administrators.
    pub address: Option<String>,
    /// `false` when nothing in the source can be changed through Inkspace.
    pub is_writable: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_connections_from_named_sources() {
        let id = Uuid::new_v4();
        assert_eq!(SourceId::connection(id).as_connection(), Some(id));
        assert_eq!(SourceId::my_files().as_connection(), None);
        assert!(SourceId::parse("team-docs").is_ok());
        for text in ["", "a/b", "A", "a b", "..", &"a".repeat(65)] {
            assert!(SourceId::parse(text).is_err(), "{text}");
        }
    }
}
