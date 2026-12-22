use jiff::Timestamp;

use crate::domains::library::DocumentPath;
use crate::shared::errors::DomainResult;

/// Most file systems allow this many bytes in a name.
const MAX_NAME_LENGTH: usize = 255;

/// Where changes go that cannot replace the file at `path`: next to it, named after the moment.
pub fn conflict_copy(path: &DocumentPath, at: Timestamp) -> DomainResult<DocumentPath> {
    let (stem, extension) = path.name().rsplit_once('.').unwrap_or((path.name(), ""));
    let ending = format!(
        " (Inkspace conflict {}).{extension}",
        at.strftime("%Y-%m-%d %H.%M.%S")
    );
    let mut length = stem.len().min(MAX_NAME_LENGTH.saturating_sub(ending.len()));
    while !stem.is_char_boundary(length) {
        length -= 1;
    }
    path.parent().child(&format!("{}{ending}", &stem[..length]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stays_in_the_folder_and_keeps_the_type() {
        let at = "2026-01-02T03:04:05Z".parse().expect("time");
        let copy = |path: &str| {
            conflict_copy(&DocumentPath::parse(path).expect("path"), at)
                .expect("name")
                .as_str()
                .to_owned()
        };
        assert_eq!(
            copy("a/plan.v2.docx"),
            "a/plan.v2 (Inkspace conflict 2026-01-02 03.04.05).docx"
        );
        assert!(copy(&format!("{}.docx", "ü".repeat(125))).len() <= MAX_NAME_LENGTH);
    }
}
