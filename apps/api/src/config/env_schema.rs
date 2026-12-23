//! API configuration parsed from environment variables. See `docs/env.md`.

use std::path::PathBuf;

use inkspace_assistant::ChatModelConfig;
use inkspace_core::{Environment, LogLevel};
use inkspace_database::{DbConfig, Env, EnvError, EnvParser};
use inkspace_editor::WopiEditorConfig;
use inkspace_middleware::origin;
use inkspace_security::AesCipher;
use url::Url;

use crate::config::sources::base_url;

const INVALID: &str = "api.config.env.invalid";

/// The setup token of `.env.sample`, which everyone can read.
const SAMPLE_SETUP_TOKEN: &str = "change-me-before-you-start";

#[derive(Clone, Debug)]
pub struct AppConfig {
    pub environment: Environment,
    pub host: String,
    pub port: u16,
    pub log_level: LogLevel,
    pub auto_migrate: bool,
    /// Exact origins browsers may call the API from, besides localhost in `local`.
    pub cors_allowed_origins: Vec<String>,
    /// Where people reach the web app.
    pub app_url: Url,
    /// Holds what people upload and what waits to be saved.
    pub data_dir: PathBuf,
    /// Lists folders of this server and other servers. Without it people only have their own files.
    pub sources_file: Option<PathBuf>,
    /// Seals the credentials of other servers.
    pub cipher: AesCipher,
    /// Bytes.
    pub max_file_size: u64,
    /// `None` without `EDITOR_URL`. Then documents can be stored but not opened.
    pub editor: Option<EditorConfig>,
    /// `None` without `BROWSER_EDITOR_DIR`. Then encrypted documents can only be downloaded.
    pub browser_editor: Option<BrowserEditorConfig>,
    /// `None` without `AI_URL`. Then no text of a document leaves the service for a model.
    pub assistant: Option<ChatModelConfig>,
    pub db: DbConfig,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EditorConfig {
    /// Where the WOPI endpoints listen.
    pub wopi_port: u16,
    pub wopi: WopiEditorConfig,
}

/// The editor for documents that the server cannot read.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BrowserEditorConfig {
    /// What `scripts/install-browser-editor.sh` made.
    pub folder: PathBuf,
    pub port: u16,
    /// Where browsers reach that port.
    pub public_url: Url,
}

impl BrowserEditorConfig {
    /// The release of the editor that `host.js` works with.
    pub const VERSION: &str = "9.3.2.3";
}

impl AppConfig {
    pub fn parse(env: &Env) -> Result<Self, EnvError> {
        let mut parser = EnvParser::new(env);
        let environment = parser.parse::<Environment>("ENVIRONMENT");
        let host = parser
            .optional("HOST")
            .unwrap_or_else(|| "127.0.0.1".to_owned());
        let port = parser.parse_or::<u16>("PORT", 3000);
        let log_level = parser.parse_or("LOG_LEVEL", LogLevel::Info);
        let auto_migrate = parser.parse_or("AUTO_MIGRATE", true);
        let cors_entries = parser
            .optional("CORS_ALLOWED_ORIGINS")
            .map(|value| comma_list(&value))
            .unwrap_or_default();
        let cors_allowed_origins: Vec<String> = cors_entries
            .iter()
            .filter_map(|entry| origin(entry))
            .collect();

        let app_url = url(&mut parser, "APP_URL", "http://localhost:4000");
        let data_dir = parser
            .optional("DATA_DIR")
            .map_or_else(|| PathBuf::from("data"), PathBuf::from);
        let sources_file = parser.optional("SOURCES_FILE").map(PathBuf::from);
        let cipher = AesCipher::parse(&parser.required("SECRET_KEY"));
        if cipher.is_err() {
            parser.reject("SECRET_KEY");
        }
        let max_file_mb = parser.parse_or::<u32>("MAX_FILE_MB", 100);
        let editor = editor(&mut parser);
        let browser_editor = browser_editor(&mut parser);
        let assistant = assistant(&mut parser);

        if port == 0 {
            parser.reject("PORT");
        }
        // Only an address of its own keeps the editor away from the keys of the web app, and its
        // pages do not work below a path.
        if browser_editor.as_ref().is_some_and(|editor| {
            editor.public_url.origin() == app_url.origin() || editor.public_url.path() != "/"
        }) {
            parser.reject("BROWSER_EDITOR_URL");
        }
        // One bad entry refuses the whole list, so a typo never narrows or widens it unnoticed.
        if cors_allowed_origins.len() != cors_entries.len() {
            parser.reject("CORS_ALLOWED_ORIGINS");
        }
        // With a public token, a stranger could become the first administrator.
        if !environment.is_local()
            && parser.optional("AUTH_SETUP_TOKEN").as_deref() == Some(SAMPLE_SETUP_TOKEN)
        {
            parser.reject("AUTH_SETUP_TOKEN");
        }
        parser.finish(INVALID)?;
        let cipher = cipher.map_err(|_| EnvError {
            key: INVALID,
            fields: vec!["SECRET_KEY"],
        })?;

        Ok(Self {
            environment,
            host,
            port,
            log_level,
            auto_migrate,
            cors_allowed_origins,
            app_url,
            data_dir,
            sources_file,
            cipher,
            max_file_size: u64::from(max_file_mb) * 1024 * 1024,
            editor,
            browser_editor,
            assistant,
            db: DbConfig::parse(env)?,
        })
    }
}

/// The address of a server, which may have a path but no query.
fn url(parser: &mut EnvParser<'_>, name: &'static str, default: &str) -> Url {
    let text = parser.optional(name).unwrap_or_else(|| default.to_owned());
    base_url(&text)
        .and_then(|url| Url::parse(&url).ok())
        .unwrap_or_else(|| {
            parser.reject(name);
            Url::parse("http://localhost").expect("an address")
        })
}

fn editor(parser: &mut EnvParser<'_>) -> Option<EditorConfig> {
    let address = parser.optional("EDITOR_URL")?;
    let port = parser.parse_or::<u16>("WOPI_PORT", 3001);
    if port == 0 {
        parser.reject("WOPI_PORT");
    }
    Some(EditorConfig {
        wopi_port: port,
        wopi: WopiEditorConfig {
            url: url(parser, "EDITOR_URL", &address),
            public_url: url(parser, "EDITOR_PUBLIC_URL", &address),
            wopi_url: url(parser, "WOPI_URL", &format!("http://localhost:{port}"))
                .as_str()
                .trim_end_matches('/')
                .to_owned(),
        },
    })
}

fn browser_editor(parser: &mut EnvParser<'_>) -> Option<BrowserEditorConfig> {
    let folder = PathBuf::from(parser.optional("BROWSER_EDITOR_DIR")?);
    let folder = folder.join(BrowserEditorConfig::VERSION);
    if !folder.is_dir() {
        parser.reject("BROWSER_EDITOR_DIR");
    }
    let port = parser.parse_or::<u16>("BROWSER_EDITOR_PORT", 3002);
    if port == 0 {
        parser.reject("BROWSER_EDITOR_PORT");
    }
    let default = format!("http://localhost:{port}");
    Some(BrowserEditorConfig {
        folder,
        port,
        public_url: url(parser, "BROWSER_EDITOR_URL", &default),
    })
}

fn assistant(parser: &mut EnvParser<'_>) -> Option<ChatModelConfig> {
    let address = parser.optional("AI_URL")?;
    Some(ChatModelConfig {
        url: url(parser, "AI_URL", &address),
        model: parser.required("AI_MODEL"),
        key: parser.optional("AI_API_KEY"),
    })
}

fn comma_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DB: [(&str, &str); 6] = [
        ("SECRET_KEY", "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
        ("DB_HOST", "localhost"),
        ("DB_PORT", "5432"),
        ("DB_NAME", "inkspace"),
        ("DB_USER", "postgres"),
        ("DB_PASSWORD", "postgres"),
    ];

    fn env(extra: &[(&str, &str)]) -> Env {
        DB.iter()
            .chain(extra)
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn refuses_the_sample_setup_token_outside_local() {
        let parse = |environment| {
            AppConfig::parse(&env(&[
                ("ENVIRONMENT", environment),
                ("AUTH_SETUP_TOKEN", SAMPLE_SETUP_TOKEN),
            ]))
        };
        assert!(parse("local").is_ok());
        assert_eq!(
            parse("production").expect_err("refused").fields,
            ["AUTH_SETUP_TOKEN"]
        );
        let sample = include_str!("../../.env.sample");
        assert!(sample.contains(&format!("AUTH_SETUP_TOKEN={SAMPLE_SETUP_TOKEN}\n")));
    }

    #[test]
    fn applies_defaults() {
        let config = AppConfig::parse(&env(&[("ENVIRONMENT", "local")])).expect("valid");
        assert_eq!(config.host, "127.0.0.1");
        assert_eq!(config.port, 3000);
        assert_eq!(config.log_level, LogLevel::Info);
        assert!(config.auto_migrate);
        assert!(config.cors_allowed_origins.is_empty());
        assert_eq!(config.app_url.as_str(), "http://localhost:4000/");
        assert_eq!(config.max_file_size, 100 * 1024 * 1024);
        assert!(config.sources_file.is_none() && config.editor.is_none());
    }

    #[test]
    fn needs_a_model_for_the_assistant() {
        let local = ("ENVIRONMENT", "local");
        let url = ("AI_URL", "http://ollama:11434/v1/");
        let missing = AppConfig::parse(&env(&[local, url])).expect_err("no model");
        assert_eq!(missing.fields, ["AI_MODEL"]);
        let config = AppConfig::parse(&env(&[local, url, ("AI_MODEL", "small")]));
        let assistant = config.expect("valid").assistant.expect("a model");
        assert_eq!(assistant.url.as_str(), "http://ollama:11434/v1");
        let config = AppConfig::parse(&env(&[local, ("AI_MODEL", "small")]));
        assert!(config.expect("valid").assistant.is_none());
    }

    #[test]
    fn parses_auto_migrate() {
        let parse = |value| {
            AppConfig::parse(&env(&[
                ("ENVIRONMENT", "production"),
                ("AUTO_MIGRATE", value),
            ]))
        };
        assert!(parse("true").expect("enabled").auto_migrate);
        assert!(!parse("false").expect("manual mode").auto_migrate);
        assert_eq!(
            parse("never").expect_err("invalid").fields,
            ["AUTO_MIGRATE"]
        );
    }

    #[test]
    fn reports_invalid_values() {
        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "qa"),
            ("PORT", "http"),
            ("LOG_LEVEL", "loud"),
            ("APP_URL", "app.example.com"),
            ("EDITOR_URL", "http://editor/?a"),
        ]))
        .expect_err("invalid");
        assert_eq!(
            error.fields,
            [
                "ENVIRONMENT",
                "PORT",
                "LOG_LEVEL",
                "APP_URL",
                "EDITOR_URL",
                "EDITOR_PUBLIC_URL"
            ]
        );
    }

    #[test]
    fn needs_a_key_of_32_bytes() {
        for key in ["", "c2hvcnQ="] {
            let error = AppConfig::parse(&env(&[("ENVIRONMENT", "local"), ("SECRET_KEY", key)]))
                .expect_err("refused");
            assert_eq!(error.fields, ["SECRET_KEY"]);
        }
    }

    #[test]
    fn the_browser_editor_needs_an_address_of_its_own() {
        let folder = tempfile::tempdir().expect("folder");
        let dir = folder.path().to_str().expect("text");
        let parse = |url: &str| {
            AppConfig::parse(&env(&[
                ("ENVIRONMENT", "local"),
                ("APP_URL", "https://ink.example"),
                ("BROWSER_EDITOR_DIR", dir),
                ("BROWSER_EDITOR_URL", url),
            ]))
        };
        let missing = parse("https://documents.example").expect_err("not installed");
        assert_eq!(missing.fields, ["BROWSER_EDITOR_DIR"]);

        std::fs::create_dir(folder.path().join(BrowserEditorConfig::VERSION)).expect("folder");
        for url in ["https://ink.example", "https://documents.example/editor"] {
            let refused = parse(url).expect_err(url);
            assert_eq!(refused.fields, ["BROWSER_EDITOR_URL"]);
        }
        let config = parse("https://documents.example").expect("valid");
        assert_eq!(config.browser_editor.expect("editor").port, 3002);
    }

    #[test]
    fn people_and_inkspace_may_reach_the_editor_at_different_addresses() {
        let editor = |extra: &[(&str, &str)]| {
            let mut vars = vec![("ENVIRONMENT", "local"), ("EDITOR_URL", "http://editor")];
            vars.extend(extra);
            AppConfig::parse(&env(&vars))
                .expect("valid")
                .editor
                .expect("editor")
        };
        let same = editor(&[]);
        assert_eq!(same.wopi.public_url, same.wopi.url);
        assert_eq!(same.wopi.wopi_url, "http://localhost:3001");
        let other = editor(&[
            ("EDITOR_PUBLIC_URL", "https://office.example.com"),
            ("WOPI_URL", "http://inkspace:3005/"),
            ("WOPI_PORT", "3005"),
        ]);
        assert_eq!(
            other.wopi.public_url.as_str(),
            "https://office.example.com/"
        );
        assert_eq!(other.wopi.wopi_url, "http://inkspace:3005");
        assert_eq!(other.wopi_port, 3005);
    }

    #[test]
    fn splits_cors_origins() {
        let config = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://app.example.com, tauri://localhost,",
            ),
        ]))
        .expect("valid");
        assert_eq!(
            config.cors_allowed_origins,
            vec!["https://app.example.com", "tauri://localhost"]
        );
    }

    #[test]
    fn refuses_cors_entries_that_are_not_origins() {
        let error = AppConfig::parse(&env(&[
            ("ENVIRONMENT", "local"),
            (
                "CORS_ALLOWED_ORIGINS",
                "https://app.example.com,.example.org",
            ),
        ]))
        .expect_err("refused");
        assert_eq!(error.fields, vec!["CORS_ALLOWED_ORIGINS"]);
    }
}
