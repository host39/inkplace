//! The editor that runs in the browser, for documents that the server cannot read.
//!
//! It has an address of its own, so that the browser keeps it away from the session and the keys of
//! the web app. The web app opens [`PAGE`] in a frame and hands over one document at a time
//! (`docs/adr/010-browser-editor.md`).

use axum::Router;
use axum::http::HeaderValue;
use axum::http::header::{CACHE_CONTROL, CONTENT_SECURITY_POLICY, CONTENT_TYPE};
use axum::response::IntoResponse;
use axum::routing::get;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;

use crate::config::BrowserEditorConfig;

const PAGE: &str = "/";
const SCRIPT: &str = "/host.js";

/// The page may load nothing from elsewhere and send nothing anywhere, whatever a document or the
/// editor tries. The editor compiles WebAssembly and has inline scripts and styles.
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
    let script = include_str!("../../browser-editor/host.js");
    (
        [
            (CONTENT_TYPE, "text/javascript; charset=utf-8"),
            (CACHE_CONTROL, "no-cache"),
        ],
        script,
    )
}
