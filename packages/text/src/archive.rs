use std::io::{Cursor, Read};

use roxmltree::{Document, ParsingOptions};
use zip::ZipArchive;

use crate::TextError;

/// The largest part that is unpacked, and all parts of a file together. A small archive can unpack
/// to any size.
const MAX_PART: u64 = 16 * 1024 * 1024;
const MAX_UNPACKED: u64 = 48 * 1024 * 1024;
const MAX_NODES: u32 = 1_000_000;

pub struct Archive {
    zip: ZipArchive<Cursor<Vec<u8>>>,
    room: u64,
}

impl Archive {
    pub fn open(content: Vec<u8>) -> Result<Self, TextError> {
        Ok(Self {
            zip: ZipArchive::new(Cursor::new(content))?,
            room: MAX_UNPACKED,
        })
    }

    /// One file of the archive. `None` when there is no such file.
    pub fn part(&mut self, name: &str) -> Result<Option<String>, TextError> {
        let part = match self.zip.by_name(name) {
            Ok(part) => part,
            Err(zip::result::ZipError::FileNotFound) => return Ok(None),
            Err(error) => return Err(error.into()),
        };
        let limit = MAX_PART.min(self.room);
        let mut content = Vec::new();
        // What the archive says about the size need not be true.
        let size = part.take(limit + 1).read_to_end(&mut content)? as u64;
        if size > limit {
            return Err(TextError::TooLarge);
        }
        self.room -= size;
        Ok(Some(String::from_utf8_lossy(&content).into_owned()))
    }

    /// The files whose names are `prefix`, a number and `.xml`, by their number.
    pub fn numbered(&self, prefix: &str) -> Vec<String> {
        let mut found: Vec<_> = self
            .zip
            .file_names()
            .filter_map(|name| {
                let name = name.ok()?;
                let number = name.strip_prefix(prefix)?.strip_suffix(".xml")?;
                Some((number.parse::<u32>().ok()?, name.to_string()))
            })
            .collect();
        found.sort();
        found.into_iter().map(|(_, name)| name).collect()
    }
}

/// Refuses documents with a DTD, which office files never have.
pub fn parse(text: &str) -> Result<Document<'_>, TextError> {
    let options = ParsingOptions {
        nodes_limit: MAX_NODES,
        ..ParsingOptions::default()
    };
    Ok(Document::parse_with_options(text, options)?)
}
