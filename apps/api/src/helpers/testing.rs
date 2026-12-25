//! Helpers for route tests: the real apps on rsauth's in-memory fakes, with files in a temporary
//! folder and a stand-in for the editor, so no test needs Postgres or a network.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::header::{AUTHORIZATION, CONTENT_TYPE};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use inkspace_assistant::{ChatModel, ChatModelConfig};
use inkspace_contracts::CertificateDto;
use inkspace_core::testing::{Connections, Edits, EncryptedFiles, FakeCloud, OpenedDocuments};
use inkspace_core::{
    AssistantService, CloudServer, ConnectionService, EditService, EncryptedFileService,
    Encryption, Environment, LibraryService, LogLevel, SearchService, ServerKind, SourceCatalog,
    SourceMonitor,
};
use inkspace_database::{DbConfig, DbSsl};
use inkspace_editor::{WopiEditor, WopiEditorConfig};
use inkspace_security::AesCipher;
use inkspace_storage::{DiskSpool, LocalStore};
use inkspace_text::OfficeText;
use rsauth::base64url::encode;
use rsauth::testing::{FakeOpaque, Fakes, SERVER};
use rsauth::{AuthConfig, RsAuth, Signups};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;
use url::Url;
use wiremock::matchers::path;
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::config::{AppConfig, EditorConfig, Sources};
use crate::helpers::auth::Directory;
use crate::helpers::encryption::Vaults;
use crate::{AppDependencies, Apps, create_apps};

const SETUP_TOKEN: &str = "a-long-enough-setup-token";
const PASSWORD: &str = "correct horse battery";
const SECRET_KEY: &str = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
const MAX_FILE_SIZE: u64 = 4 * 1024 * 1024;

/// Local config whose database is unreachable (port 1), so readiness reports `down`.
pub fn config() -> AppConfig {
    AppConfig {
        environment: Environment::Local,
        host: "127.0.0.1".to_owned(),
        port: 3000,
        log_level: LogLevel::Error,
        auto_migrate: false,
        cors_allowed_origins: Vec::new(),
        app_url: Url::parse("https://ink.example").expect("address"),
        data_dir: "data".into(),
        sources_file: None,
        cipher: AesCipher::parse(SECRET_KEY).expect("key"),
        max_file_size: MAX_FILE_SIZE,
        editor: None,
        browser_editor: None,
        assistant: None,
        db: DbConfig {
            host: "127.0.0.1".to_owned(),
            port: 1,
            database: "test".to_owned(),
            username: "postgres".to_owned(),
            password: "postgres".to_owned(),
            ssl: DbSsl::Disabled,
            pool_max: 1,
            connection_timeout: Duration::from_millis(500),
        },
    }
}

/// The app for people on `config`, without an editor.
pub async fn app_with(config: AppConfig) -> Router {
    let disk = tempfile::tempdir().expect("folder");
    build(config, disk.path(), Arc::default()).await.api
}

pub async fn app() -> Router {
    app_with(config()).await
}

/// Two folders of the server (`team` for everyone, `archive` for administrators, read only) and one
/// Nextcloud server.
async fn build(config: AppConfig, disk: &std::path::Path, cloud: Arc<FakeCloud>) -> Apps {
    let auth_config = AuthConfig::builder()
        .public_url(SERVER)
        .setup_token(SETUP_TOKEN)
        .opaque_setup(Fakes::SETUP)
        .registration(Signups::Open)
        .vault(true)
        .build()
        .expect("valid auth config");
    let auth = RsAuth::builder()
        .ports(Fakes::new().ports())
        .config(auth_config)
        .build()
        .await
        .expect("rsauth on fakes");

    let mut sources = String::new();
    for (id, settings) in [
        ("archive", ""),
        ("team", "access = \"read_write\"\naudience = \"everyone\""),
    ] {
        let path = disk.join(id);
        std::fs::create_dir_all(&path).expect("folder");
        sources +=
            &format!("[[folder]]\nid = \"{id}\"\nname = \"{id}\"\npath = {path:?}\n{settings}\n");
    }
    let sources = Sources::parse(&sources).expect("valid sources");
    let connections = Arc::new(ConnectionService::new(
        vec![CloudServer {
            id: "cloud".to_owned(),
            name: "Cloud".to_owned(),
            kind: ServerKind::Nextcloud,
            url: "http://cloud".to_owned(),
            public_url: "https://cloud.example".to_owned(),
            oauth: None,
        }],
        Arc::new(Connections::default()),
        cloud,
        Arc::new(config.cipher.clone()),
    ));
    let local = LocalStore::new(disk.join("files"), sources.folders, MAX_FILE_SIZE);
    let catalog = Arc::new(SourceCatalog::new(Arc::new(local), connections.clone()));
    let spool = DiskSpool::open(disk.join("spool"), MAX_FILE_SIZE).expect("spool");
    let editor = config
        .editor
        .as_ref()
        .map(|editor| Arc::new(WopiEditor::new(editor.wopi.clone()).expect("editor")));
    let contents = DiskSpool::open(disk.join("encrypted"), MAX_FILE_SIZE).expect("contents");
    let encryption: Arc<dyn Encryption> = Arc::new(Vaults::new(&auth));
    let opened = Arc::<OpenedDocuments>::default();
    let edits = Arc::new(EditService::new(
        Arc::new(Edits::default()),
        catalog.clone(),
        opened.clone(),
        Arc::new(Directory(auth.service().clone())),
        encryption.clone(),
        Arc::new(spool),
        editor.clone().map(|editor| editor as _),
    ));
    let encrypted = EncryptedFileService::new(
        Arc::new(EncryptedFiles::default()),
        Arc::new(contents),
        encryption.clone(),
        catalog.clone(),
        edits.clone(),
    );
    let library = Arc::new(LibraryService::new(
        catalog.clone(),
        connections.clone(),
        encryption,
        opened,
    ));
    let search = Arc::new(SearchService::new(library.clone(), Arc::new(OfficeText)));
    let assistant = config.assistant.as_ref().map(|model| {
        let model = Arc::new(ChatModel::new(model.clone()).expect("a client"));
        Arc::new(AssistantService::new(model, search.clone()))
    });
    create_apps(AppDependencies {
        db: inkspace_database::create_pool(&config.db),
        config,
        auth,
        library,
        monitor: Arc::new(SourceMonitor::new(catalog)),
        search,
        assistant,
        certificates: vec![CertificateDto {
            server_name: "Cloud".to_owned(),
            server_url: "https://cloud.example".to_owned(),
            subject: "CN=cloud.example".to_owned(),
            issuer: "CN=Home CA".to_owned(),
            fingerprint: "AB:CD".to_owned(),
            expires_at: "2030-01-01T00:00:00Z".to_owned(),
        }],
        connections,
        edits,
        encrypted: Arc::new(encrypted),
        editor,
    })
}

pub struct Server {
    pub app: Router,
    pub wopi: Router,
    /// Holds `team`, `archive` and `files/<user id>`.
    pub disk: TempDir,
    pub cloud: Arc<FakeCloud>,
    /// The session of the administrator.
    pub owner: String,
    _editor: MockServer,
}

impl Server {
    pub async fn start() -> Self {
        let editor = MockServer::start().await;
        let discovery = r#"<wopi-discovery><net-zone name="external-http"><app name="Word">
            <action name="edit" ext="docx" urlsrc="http://inner/word/edit?"/>
            <action name="view" ext="docx" urlsrc="http://inner/word/view?"/>
            </app></net-zone></wopi-discovery>"#;
        Mock::given(path("/hosting/discovery"))
            .respond_with(ResponseTemplate::new(200).set_body_string(discovery))
            .mount(&editor)
            .await;
        // The model answers with the last thing it was asked, so tests see what it gets.
        Mock::given(path("/v1/chat/completions"))
            .respond_with(|request: &wiremock::Request| {
                let asked: Value = request.body_json().expect("json");
                let content = &asked["messages"][1]["content"];
                ResponseTemplate::new(200)
                    .set_body_json(json!({ "choices": [{ "message": { "content": content } }] }))
            })
            .mount(&editor)
            .await;
        let config = AppConfig {
            assistant: Some(ChatModelConfig {
                url: Url::parse(&format!("{}/v1", editor.uri())).expect("address"),
                model: "small".to_owned(),
                key: None,
            }),
            editor: Some(EditorConfig {
                wopi_port: 3001,
                wopi: WopiEditorConfig {
                    url: Url::parse(&editor.uri()).expect("address"),
                    public_url: Url::parse("https://office.example").expect("address"),
                    wopi_url: "http://ink:3001".to_owned(),
                },
            }),
            ..config()
        };
        let disk = tempfile::tempdir().expect("folder");
        let cloud = Arc::<FakeCloud>::default();
        let apps = build(config, disk.path(), cloud.clone()).await;
        let owner = register(&apps.api, "owner").await;
        Self {
            app: apps.api,
            wopi: apps.wopi.expect("an editor"),
            disk,
            cloud,
            owner,
            _editor: editor,
        }
    }

    /// Sends a request with the administrator's session.
    pub async fn owner(&self, method: Method, uri: &str, body: impl Into<Body>) -> TestResponse {
        self.with(&self.owner, method, uri, body).await
    }

    pub async fn with(
        &self,
        token: &str,
        method: Method,
        uri: &str,
        body: impl Into<Body>,
    ) -> TestResponse {
        send(self.app.clone(), request(method, uri, Some(token), body)).await
    }

    pub fn write(&self, path: &str, text: &str) {
        std::fs::write(self.disk.path().join(path), text).expect("written");
    }

    pub fn text(&self, path: &str) -> String {
        std::fs::read_to_string(self.disk.path().join(path)).expect("readable")
    }
}

pub fn request(
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: impl Into<Body>,
) -> Request<Body> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header(CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        builder = builder.header(AUTHORIZATION, format!("Bearer {token}"));
    }
    builder.body(body.into()).expect("request")
}

/// Registers an account and returns its session. The first one becomes the administrator.
pub async fn register(app: &Router, username: &str) -> String {
    let post = |uri: &str, body: Value| {
        send(
            app.clone(),
            request(Method::POST, uri, None, body.to_string()),
        )
    };
    let start = post(
        "/api/auth/opaque/register/start",
        json!({
            "username": username,
            "registrationRequest": encode(&FakeOpaque::request()),
        }),
    )
    .await;
    assert_eq!(start.status, StatusCode::OK, "{}", start.body);
    let finish = post(
        "/api/auth/opaque/register/finish",
        json!({
            "registration": start.body["data"]["registration"],
            "displayName": username,
            "setupToken": SETUP_TOKEN,
            "registrationRecord": encode(&FakeOpaque::upload(PASSWORD)),
        }),
    )
    .await;
    assert_eq!(finish.status, StatusCode::CREATED, "{}", finish.body);
    finish.body["data"]["token"]
        .as_str()
        .expect("a session")
        .to_owned()
}

pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    /// `null` when the body is not JSON.
    pub body: Value,
    pub text: String,
}

pub async fn send(app: Router, request: Request<Body>) -> TestResponse {
    let response = app.oneshot(request).await.expect("infallible router");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes();
    TestResponse {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        text: String::from_utf8_lossy(&bytes).into_owned(),
    }
}

pub async fn get(app: Router, uri: &str) -> TestResponse {
    let request = Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("request");
    send(app, request).await
}
