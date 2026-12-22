//! Names and content of files. The record of a file names its version, and the content is sealed for
//! the file and that version, so a server cannot pair a record with other content.

use rsauth::vault::{
    Envelope, FILE_CHUNK_BYTES, FILE_HEADER_BYTES, FileOpener, FileSealer, OsRandom,
    SEALED_CHUNK_BYTES,
};
use wasm_bindgen::prelude::wasm_bindgen;

use crate::error::Failure;
use crate::{Outcome, Vault, read, write};

const RECORD: &str = "inkspace/record/v1";
const KIND: &str = "file";
const CONTENT: &str = "inkspace/content/v1";

fn content_id(id: &str, version: &str) -> String {
    format!("{id}/{version}")
}

#[wasm_bindgen]
impl Vault {
    /// Seals the record of the file `id`, a JSON text. Returns `{ kid, sealed }` as JSON.
    #[wasm_bindgen(js_name = sealRecord)]
    pub fn seal_record(&self, id: &str, record: &str) -> Outcome<String> {
        let sealed = self
            .keys
            .seal_json(&mut OsRandom, RECORD, KIND, id, record)
            .map_err(Failure::from)?;
        Ok(write(&sealed)?)
    }

    /// The record of the file `id` from `{ kid, sealed }`.
    #[wasm_bindgen(js_name = openRecord)]
    pub fn open_record(&self, id: &str, envelope: &str) -> Outcome<String> {
        let envelope: Envelope = read(envelope)?;
        let record = self
            .keys
            .open_json(RECORD, KIND, id, &envelope)
            .map_err(Failure::from)?;
        Ok(record.to_string())
    }

    #[wasm_bindgen(js_name = sealContent)]
    pub fn seal_content(&self, id: &str, version: &str) -> ContentSealer {
        let id = content_id(id, version);
        ContentSealer(self.keys.file_sealer(&mut OsRandom, CONTENT, &id))
    }

    /// `header` is the first [`content_header_bytes`] of `size` sealed bytes.
    #[wasm_bindgen(js_name = openContent)]
    pub fn open_content(
        &self,
        id: &str,
        version: &str,
        header: &[u8],
        size: f64,
    ) -> Outcome<ContentOpener> {
        let id = content_id(id, version);
        let opener = self
            .keys
            .file_opener(CONTENT, &id, header, size as u64)
            .map_err(Failure::from)?;
        Ok(ContentOpener(opener))
    }
}

/// For a new file, or a new version of one.
#[wasm_bindgen(js_name = newId)]
pub fn new_id() -> String {
    rsauth::vault::new_id(&mut OsRandom)
}

#[wasm_bindgen(js_name = contentHeaderBytes)]
pub fn content_header_bytes() -> usize {
    FILE_HEADER_BYTES
}

#[wasm_bindgen(js_name = contentChunkBytes)]
pub fn content_chunk_bytes() -> usize {
    FILE_CHUNK_BYTES
}

#[wasm_bindgen(js_name = sealedChunkBytes)]
pub fn sealed_chunk_bytes() -> usize {
    SEALED_CHUNK_BYTES
}

/// Seals content one chunk after the other.
#[wasm_bindgen]
pub struct ContentSealer(FileSealer);

#[wasm_bindgen]
impl ContentSealer {
    /// Goes in front of the chunks.
    pub fn header(&self) -> Vec<u8> {
        self.0.header().to_vec()
    }

    pub fn seal(&mut self, chunk: &[u8], is_last: bool) -> Outcome<Vec<u8>> {
        Ok(self.0.seal(chunk, is_last).map_err(Failure::from)?)
    }
}

#[wasm_bindgen]
pub struct ContentOpener(FileOpener);

#[wasm_bindgen]
impl ContentOpener {
    pub fn chunks(&self) -> f64 {
        self.0.chunks() as f64
    }

    pub fn open(&self, index: f64, sealed: &[u8]) -> Outcome<Vec<u8>> {
        let chunk = self.0.open(index as u64, sealed).map_err(Failure::from)?;
        Ok(chunk.to_vec())
    }
}
