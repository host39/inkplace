//! The editor that runs in the browser, for documents that the server cannot read.
//!
//! It has an address of its own, so that the browser keeps it away from the session and the keys of
//! the web app. The web app opens [`PAGE`] in a frame and hands over one document at a time
//! (`docs/adr/010-browser-editor.md`).

use axum::Router;
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE};
use axum::http::{HeaderName, HeaderValue};
use axum::response::IntoResponse;
use axum::routing::get;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::config::BrowserEditorConfig;

const PAGE: &str = "/";
const SCRIPT: &str = "/host.js";

/// The page may load nothing from elsewhere and connect to nothing, whatever a document or the
/// editor tries. That it does not leave for another address is up to `frame-src` of the web app
/// (`docs/deployment-container.md`). The editor compiles WebAssembly and has inline scripts and styles.
const POLICY: &str = "default-src 'self' blob: data: 'unsafe-inline' 'unsafe-eval'; \
                      base-uri 'none'; form-action 'none'; object-src 'none'";

pub fn router(config: &BrowserEditorConfig, app_origin: &str) -> Router {
    let policy = format!("{POLICY}; frame-ancestors 'self' {app_origin}");
    let policy = HeaderValue::from_str(&policy).expect("an origin is ASCII");
    // The folder names its version, so its files never change.
    let files = Router::new()
        .fallback_service(ServeDir::new(&config.folder).precompressed_br())
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=31536000, immutable"),
        ));
    Router::new()
        .route(PAGE, get(page))
        .route(SCRIPT, get(script))
        .nest(&format!("/{}", BrowserEditorConfig::VERSION), files)
        .layer(SetResponseHeaderLayer::overriding(
            CONTENT_SECURITY_POLICY,
            policy,
        ))
        // Asks for a process of its own, so that a document that crashes the editor leaves the web
        // app running.
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("origin-agent-cluster"),
            HeaderValue::from_static("?1"),
        ))
}

async fn page() -> impl IntoResponse {
    let page = include_str!("../../browser-editor/index.html");
    (
        [
            (CONTENT_TYPE, "text/html; charset=utf-8"),
            (CACHE_CONTROL, "no-cache"),
        ],
        page,
    )
}

async fn script() -> impl IntoResponse {
    let script = include_str!("../../browser-editor/host.js")
        .replace("{{version}}", BrowserEditorConfig::VERSION);
    (
        [
            (CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (CACHE_CONTROL, "no-cache"),
        ],
        script,
    )
}

#[cfg(test)]
mod tests {
    use axum::http::Method;
    use url::Url;

    use super::*;
    use crate::helpers::testing::{TestResponse, request, send};

    #[tokio::test]
    async fn the_editor_can_reach_nothing_and_only_the_web_app_may_open_it() {
        let folder = tempfile::tempdir().expect("folder");
        std::fs::write(folder.path().join("api.js"), "editor").expect("file");
        let config = BrowserEditorConfig {
            folder: folder.path().to_owned(),
            port: 3002,
            public_url: Url::parse("http://localhost:3002").expect("address"),
        };
        let app = router(&config, "https://ink.example");
        let get = async |uri: &str| -> TestResponse {
            send(app.clone(), request(Method::GET, uri, None, "")).await
        };

        let file = format!("/{}/api.js", BrowserEditorConfig::VERSION);
        for uri in [PAGE, SCRIPT, &file] {
            let response = get(uri).await;
            assert!(response.status.is_success(), "{uri}");
            let policy = response.headers["content-security-policy"]
                .to_str()
                .expect("text");
            assert!(
                policy.starts_with("default-src 'self' blob: data:"),
                "{uri}"
            );
            assert!(policy.ends_with("frame-ancestors 'self' https://ink.example"));
            assert_eq!(response.headers["origin-agent-cluster"], "?1", "{uri}");
        }
        assert_eq!(get(&file).await.text, "editor");
        assert!(!get(SCRIPT).await.text.contains("{{version}}"));
        assert_eq!(get("/api.js").await.status, 404);
    }
}
