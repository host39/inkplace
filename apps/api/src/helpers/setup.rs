//! `server setup <file>`: gives a new server the secrets it cannot start without.

use std::fs::OpenOptions;
use std::io::{self, Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use rsauth::base64url;
use rsauth::opaque::generate_setup;

const PASSWORD_SETUP: &str = "AUTH_OPAQUE_SETUP";
const ENCRYPTION_KEY: &str = "AUTH_ENCRYPTION_KEY";
const SECRET_KEY: &str = "SECRET_KEY";

/// Adds each missing secret to the environment file at `path` and returns the names it added.
/// Creates the file readable by its owner only. Never changes a line that is there: a new value
/// would lock every account out or make stored credentials unreadable.
pub fn add_secrets(path: &Path) -> io::Result<Vec<&'static str>> {
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .mode(0o600)
        .open(path)?;
    let mut text = String::new();
    file.read_to_string(&mut text)?;

    let mut added = Vec::new();
    if !text.is_empty() && !text.ends_with('\n') {
        file.write_all(b"\n")?;
    }
    for (name, value) in [
        (PASSWORD_SETUP, generate_setup()),
        (ENCRYPTION_KEY, base64url::encode(&random_key()?)),
        (SECRET_KEY, BASE64_STANDARD.encode(random_key()?)),
    ] {
        if !is_set(&text, name) {
            file.write_all(format!("{name}={value}\n").as_bytes())?;
            added.push(name);
        }
    }
    file.sync_all()?;
    Ok(added)
}

fn random_key() -> io::Result<[u8; 32]> {
    let mut key = [0; 32];
    getrandom::fill(&mut key)?;
    Ok(key)
}

fn is_set(text: &str, name: &str) -> bool {
    text.lines()
        .filter_map(|line| line.split_once('='))
        .any(|(key, value)| key.trim() == name && !value.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use inkspace_security::AesCipher;
    use rsauth::AuthConfig;

    use super::*;

    #[test]
    fn adds_only_what_is_missing() {
        let folder = tempfile::tempdir().expect("folder");
        let path = folder.path().join("api.env");
        assert_eq!(
            add_secrets(&path).expect("created"),
            [PASSWORD_SETUP, ENCRYPTION_KEY, SECRET_KEY]
        );
        let mode = fs::metadata(&path).expect("file").permissions().mode();
        assert_eq!(mode & 0o777, 0o600);

        let first = fs::read_to_string(&path).expect("text");
        assert!(add_secrets(&path).expect("complete").is_empty());
        assert_eq!(fs::read_to_string(&path).expect("text"), first);

        let mut vars: HashMap<String, String> = first
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(name, value)| (name.to_owned(), value.to_owned()))
            .collect();
        let address = "https://ink.example".to_owned();
        vars.insert("AUTH_PUBLIC_URL".to_owned(), address);
        AuthConfig::parse(&vars).expect("rsauth accepts the values");
        AesCipher::parse(&vars[SECRET_KEY]).expect("so does the cipher");
    }

    #[test]
    fn keeps_what_the_operator_wrote() {
        let folder = tempfile::tempdir().expect("folder");
        let path = folder.path().join("api.env");
        fs::write(&path, "AUTH_ENCRYPTION_KEY=mine\nPORT=3000").expect("written");
        assert_eq!(
            add_secrets(&path).expect("added"),
            [PASSWORD_SETUP, SECRET_KEY]
        );
        let text = fs::read_to_string(&path).expect("text");
        assert!(text.starts_with("AUTH_ENCRYPTION_KEY=mine\nPORT=3000\nAUTH_OPAQUE_SETUP="));
    }
}
