//! Talks to the document server (Euro-Office, or another WOPI client such as Collabora Online).
//! See `docs/adr/007-editor-and-clients.md`.

mod discovery;
mod proof;
mod wopi_editor;

pub use crate::proof::Proof;
pub use crate::wopi_editor::{WopiEditor, WopiEditorConfig};
