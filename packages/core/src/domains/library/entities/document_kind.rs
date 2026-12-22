/// What a file is edited as. Files of any other type are not part of the library.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum DocumentKind {
    Document,
    Spreadsheet,
    Presentation,
}

const DOCUMENTS: &[&str] = &[
    "doc", "docm", "docx", "dot", "dotm", "dotx", "fodt", "odt", "ott", "rtf",
];
const SPREADSHEETS: &[&str] = &[
    "csv", "fods", "ods", "ots", "xls", "xlsb", "xlsm", "xlsx", "xlt", "xltm", "xltx",
];
const PRESENTATIONS: &[&str] = &[
    "fodp", "odp", "otp", "pot", "potm", "potx", "pps", "ppsm", "ppsx", "ppt", "pptm", "pptx",
];

impl DocumentKind {
    pub const ALL: [Self; 3] = [Self::Document, Self::Spreadsheet, Self::Presentation];

    /// The kind of a file by the extension of its name.
    pub fn of(name: &str) -> Option<Self> {
        let extension = extension(name)?;
        Self::ALL
            .into_iter()
            .find(|kind| kind.extensions().contains(&extension.as_str()))
    }

    /// Lowercase and without the dot.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Document => DOCUMENTS,
            Self::Spreadsheet => SPREADSHEETS,
            Self::Presentation => PRESENTATIONS,
        }
    }
}

/// The lowercase extension of a file name. A name that only starts with a dot has none.
pub fn extension(name: &str) -> Option<String> {
    let (stem, extension) = name.rsplit_once('.')?;
    (!stem.is_empty() && !extension.is_empty()).then(|| extension.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_office_files_by_extension() {
        assert_eq!(DocumentKind::of("a.docx"), Some(DocumentKind::Document));
        assert_eq!(DocumentKind::of("a.b.ODS"), Some(DocumentKind::Spreadsheet));
        assert_eq!(DocumentKind::of("a.pptx"), Some(DocumentKind::Presentation));
        for name in ["a.txt", "docx", ".docx", "a.", "a"] {
            assert_eq!(DocumentKind::of(name), None, "{name}");
        }
    }
}
