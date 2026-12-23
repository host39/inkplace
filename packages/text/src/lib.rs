//! Reads the text out of office files (`TextReader` of the core).
//!
//! Files come from anywhere, so every size is limited and nothing outside the file is looked at.
//! The binary formats before 2007 and RTF have no text here: those files are found by name.

mod archive;
mod open_document;
mod open_xml;

use async_trait::async_trait;
use inkspace_core::{DomainError, DomainResult, TextReader, extension};

use crate::archive::{Archive, parse};

/// More text than this does not make a file easier to find.
const MAX_TEXT: usize = 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum TextError {
    #[error("text.archive.invalid: {0}")]
    Archive(#[from] zip::result::ZipError),
    #[error("text.part.unreadable: {0}")]
    Part(#[from] std::io::Error),
    #[error("text.part.too-large")]
    TooLarge,
    #[error("text.part.invalid: {0}")]
    Xml(#[from] roxmltree::Error),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct OfficeText;

#[async_trait]
impl TextReader for OfficeText {
    async fn text(&self, name: &str, content: Vec<u8>) -> DomainResult<String> {
        let extension = extension(name).unwrap_or_default();
        tokio::task::spawn_blocking(move || read(&extension, content))
            .await
            .map_err(|error| DomainError::internal("text.read.stopped", error))?
            .map_err(|error| DomainError::internal("text.read.failed", error))
    }
}

fn read(extension: &str, content: Vec<u8>) -> Result<String, TextError> {
    let mut text = Text::default();
    match extension {
        "docx" | "docm" | "dotx" | "dotm" => {
            open_xml::document(&mut Archive::open(content)?, &mut text)?;
        }
        "xlsx" | "xlsm" | "xltx" | "xltm" => {
            open_xml::workbook(&mut Archive::open(content)?, &mut text)?;
        }
        "pptx" | "pptm" | "potx" | "potm" | "ppsx" | "ppsm" => {
            open_xml::slides(&mut Archive::open(content)?, &mut text)?;
        }
        "odt" | "ott" | "ods" | "ots" | "odp" | "otp" => {
            if let Some(part) = Archive::open(content)?.part("content.xml")? {
                open_document::content(&parse(&part)?, &mut text);
            }
        }
        "fodt" | "fods" | "fodp" => {
            open_document::content(&parse(&String::from_utf8_lossy(&content))?, &mut text);
        }
        "csv" => text.push(&String::from_utf8_lossy(&content)),
        _ => {}
    }
    Ok(text.0.trim().to_owned())
}

/// Text up to [`MAX_TEXT`].
#[derive(Debug, Default)]
struct Text(String);

impl Text {
    fn push(&mut self, text: &str) {
        let room = MAX_TEXT.saturating_sub(self.0.len());
        let end = (0..=room.min(text.len()))
            .rev()
            .find(|at| text.is_char_boundary(*at))
            .unwrap_or_default();
        self.0.push_str(&text[..end]);
    }

    /// Ends a paragraph or a row.
    fn end_line(&mut self) {
        if !self.0.is_empty() && !self.0.ends_with('\n') {
            self.push("\n");
        }
    }

    fn is_full(&self) -> bool {
        self.0.len() >= MAX_TEXT
    }
}

#[cfg(test)]
mod tests;
