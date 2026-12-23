//! What the app remembers on this device: the server and the trusted certificates.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::Url;

use crate::certificate::Trusted;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Settings {
    /// Set once a server answered as Inkspace.
    pub server: Option<Url>,
    #[serde(default)]
    pub trusted: Vec<Trusted>,
}

impl Settings {
    /// Replaces an earlier certificate of the same host.
    pub fn trust(&mut self, trusted: Trusted) {
        self.forget(&trusted.host);
        self.trusted.push(trusted);
    }

    pub fn forget(&mut self, host: &str) {
        self.trusted.retain(|known| known.host != host);
    }

    pub fn knows(&self, host: &str) -> bool {
        self.trusted.iter().any(|known| known.host == host)
    }
}

/// The file with the settings, in the app's own configuration folder.
pub struct SettingsFile(pub PathBuf);

impl SettingsFile {
    /// The defaults when there is no file yet.
    pub fn read(&self) -> io::Result<Settings> {
        match fs::read(&self.0) {
            Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Settings::default()),
            Err(error) => Err(error),
        }
    }

    /// Replaces the file as a whole, so a crash never leaves half of it.
    pub fn write(&self, settings: &Settings) -> io::Result<()> {
        if let Some(folder) = self.0.parent() {
            fs::create_dir_all(folder)?;
        }
        let next = self.0.with_extension("json.new");
        fs::write(&next, serde_json::to_vec_pretty(settings)?)?;
        fs::rename(&next, &self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trusted(host: &str, certificate: &str) -> Trusted {
        Trusted {
            host: host.to_owned(),
            certificate: certificate.to_owned(),
        }
    }

    #[test]
    fn trusts_one_certificate_for_each_host() {
        let mut settings = Settings::default();
        settings.trust(trusted("a.lan", "one"));
        settings.trust(trusted("b.lan", "one"));
        settings.trust(trusted("a.lan", "two"));
        assert_eq!(
            settings.trusted,
            [trusted("b.lan", "one"), trusted("a.lan", "two")]
        );
        settings.forget("a.lan");
        assert!(!settings.knows("a.lan"));
        assert!(settings.knows("b.lan"));
    }

    #[test]
    fn survives_a_restart() {
        let folder = tempfile::tempdir().expect("a folder");
        let file = SettingsFile(folder.path().join("inkspace").join("settings.json"));
        assert_eq!(file.read().expect("no file yet"), Settings::default());
        let mut settings = Settings {
            server: Some(Url::parse("https://a.lan").expect("an address")),
            ..Settings::default()
        };
        settings.trust(trusted("a.lan", "one"));
        file.write(&settings).expect("written");
        assert_eq!(file.read().expect("read"), settings);
    }
}
