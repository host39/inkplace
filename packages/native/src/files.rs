//! Saves a file where the person chooses. A page gets no path and no other access to files.

use std::io::{self, Write};

use tauri::{AppHandle, Runtime};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};

/// `false` when the person cancelled. Android answers with a `content://` address, which the file
/// plugin opens.
pub fn save<R: Runtime>(app: &AppHandle<R>, name: &str, content: &[u8]) -> io::Result<bool> {
    let picked = app
        .dialog()
        .file()
        .set_file_name(suggestion(name))
        .blocking_save_file();
    let Some(path) = picked else {
        return Ok(false);
    };
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    let mut file = app.fs().open(path, options)?;
    file.write_all(content)?;
    file.flush()?;
    Ok(true)
}

/// The name without folders and characters that do not show.
fn suggestion(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or_default();
    let clean: String = last.chars().filter(|c| !c.is_control()).collect();
    match clean.trim() {
        "" | "." | ".." => "download".to_owned(),
        clean => clean.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggests_a_plain_name() {
        assert_eq!(suggestion("Budget 2027.xlsx"), "Budget 2027.xlsx");
        assert_eq!(suggestion("../../.bashrc"), ".bashrc");
        assert_eq!(suggestion("C:\\Users\\me\\a.docx"), "a.docx");
        assert_eq!(suggestion("re\nport\0.docx"), "report.docx");
        for name in ["", " ", "a/", ".."] {
            assert_eq!(suggestion(name), "download", "{name:?}");
        }
    }
}
