use std::fmt;

use crate::shared::errors::{DomainError, DomainResult};

/// Names of unfinished files and folders start with this. They sit next to their destination, so
/// finishing one is a rename on the same disk. Clients can neither see nor name them.
pub const STAGING_PREFIX: &str = ".inkspace-part-";

const MAX_LENGTH: usize = 4096;
const MAX_NAME_LENGTH: usize = 255;

/// A path inside a source: names joined with `/`, without a leading or trailing `/`. The source
/// itself is the empty path.
///
/// This only rejects paths that can never be meant. The store keeps a path inside its source when
/// it opens the file, also when a link on the way leads elsewhere.
#[derive(Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DocumentPath(String);

impl DocumentPath {
    pub fn parse(text: &str) -> DomainResult<Self> {
        let valid = text.is_empty() || (text.len() <= MAX_LENGTH && text.split('/').all(is_name));
        if valid {
            Ok(Self(text.to_owned()))
        } else {
            Err(DomainError::validation(
                "The path must be names joined with '/', inside the source.",
            )
            .with_field("path"))
        }
    }

    pub fn root() -> Self {
        Self::default()
    }

    pub fn is_root(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The last name, empty for the source itself.
    pub fn name(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or_default()
    }

    /// The folder this path is in. The source is its own parent.
    #[must_use]
    pub fn parent(&self) -> Self {
        Self(
            self.0
                .rsplit_once('/')
                .map(|(parent, _)| parent.to_owned())
                .unwrap_or_default(),
        )
    }

    /// `name` inside this folder.
    pub fn child(&self, name: &str) -> DomainResult<Self> {
        if self.is_root() {
            Self::parse(name)
        } else {
            Self::parse(&format!("{}/{name}", self.0))
        }
    }

    /// Whether this path is `folder` or lies in it.
    pub fn is_within(&self, folder: &Self) -> bool {
        folder.is_root()
            || self
                .0
                .strip_prefix(&folder.0)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

impl fmt::Display for DocumentPath {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

fn is_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..")
        && name.len() <= MAX_NAME_LENGTH
        && !name.contains('\0')
        && !name.starts_with(STAGING_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> DocumentPath {
        DocumentPath::parse(text).expect("valid path")
    }

    #[test]
    fn accepts_names_inside_the_source() {
        for text in ["", "a", "a/b.txt", ".hidden", "a b/ü/..c", "back\\slash"] {
            assert_eq!(path(text).as_str(), text);
        }
    }

    #[test]
    fn refuses_paths_that_leave_the_source_or_name_nothing() {
        let long = "a".repeat(MAX_NAME_LENGTH + 1);
        for text in [
            "/etc/passwd",
            "..",
            "a/../b",
            "a/./b",
            "a//b",
            "a/",
            "a\0b",
            ".inkspace-part-1",
            "a/.inkspace-part-1/b",
            &long,
        ] {
            assert!(DocumentPath::parse(text).is_err(), "{text:?}");
        }
    }

    #[test]
    fn splits_into_parent_and_name() {
        assert_eq!(path("a/b/c").parent(), path("a/b"));
        assert_eq!(path("a/b/c").name(), "c");
        assert_eq!(path("a").parent(), DocumentPath::root());
        assert_eq!(DocumentPath::root().parent(), DocumentPath::root());
        assert_eq!(DocumentPath::root().child("a").expect("child"), path("a"));
        assert!(path("a").child("b/../c").is_err());
    }

    #[test]
    fn knows_what_lies_in_a_folder() {
        assert!(path("a/b").is_within(&path("a")));
        assert!(path("a").is_within(&path("a")));
        assert!(path("a").is_within(&DocumentPath::root()));
        assert!(!path("ab").is_within(&path("a")));
        assert!(!path("a").is_within(&path("a/b")));
    }
}
