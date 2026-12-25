//! HTTP adapter: builds the axum apps from their dependencies.
//!
//! The server gets its dependencies from [`helpers::bootstrap::ApiContext::create`].
//! Route handlers never wire services themselves.

pub mod config;
pub mod helpers;
pub mod routes;

use std::sync::Arc;

use axum::Router;
use axum::middleware::from_fn;
use inkspace_contracts::CertificateDto;
use inkspace_core::{
    AssistantService, ConnectionService, EditService, EncryptedFileService, LibraryService,
    SearchService, SourceMonitor,
};
use inkspace_database::DbPool;
use inkspace_editor::WopiEditor;
use inkspace_middleware::{
    CorsOptions, catch_panics, cors, method_not_allowed, not_found, request_id, request_logger,
    security_headers,
};
use rsauth::RsAuth;

pub use crate::config::{AppConfig, AppState};
use crate::helpers::auth::Sessions;
use crate::routes::wopi::WopiState;

pub struct AppDependencies {
    pub config: AppConfig,
    pub db: DbPool,
    pub auth: RsAuth,
    pub library: Arc<LibraryService>,
    pub monitor: Arc<SourceMonitor>,
    pub search: Arc<SearchService>,
    /// `None` without `AI_URL`. Then nothing is sent to a language model.
    pub assistant: Option<Arc<AssistantService>>,
    pub certificates: Vec<CertificateDto>,
    pub connections: Arc<ConnectionService>,
    pub edits: Arc<EditService>,
    pub encrypted: Arc<EncryptedFileService>,
    /// `None` without an editor. Then nothing answers under `/wopi`.
    pub editor: Option<Arc<WopiEditor>>,
}

pub struct Apps {
    /// For people.
    pub api: Router,
    /// For the editor, on a port of its own that only the editor reaches.
    pub wopi: Option<Router>,
    /// The editor that runs in the browser, on an address of its own.
    pub browser_editor: Option<Router>,
}

pub fn create_apps(dependencies: AppDependencies) -> Apps {
    let AppDependencies {
        config,
        db,
        auth,
        library,
        monitor,
        search,
        assistant,
        certificates,
        connections,
        edits,
        encrypted,
        editor,
    } = dependencies;

    let app_origin = config.app_url.origin().ascii_serialization();
    let browser_editor = config.browser_editor.as_ref().map(|editor| {
        routes::browser_editor::router(editor, &app_origin).layer(from_fn(security_headers))
    });
    let wopi = editor.map(|editor| {
        let state = WopiState {
            edits: Arc::clone(&edits),
            editor,
            app_origin: app_origin.into(),
        };
        let router = routes::wopi::router()
            .method_not_allowed_fallback(method_not_allowed)
            .fallback(not_found);
        router
            .layer(catch_panics())
            .layer(from_fn(request_logger))
            .layer(from_fn(request_id))
            .layer(from_fn(security_headers))
            .with_state(state)
    });

    let cors_options = CorsOptions {
        allow_localhost: config.environment.is_local(),
        allowed_origins: config.cors_allowed_origins.clone(),
    };
    let state = AppState {
        config: Arc::new(config),
        db,
        sessions: Sessions(Arc::clone(auth.service())),
        library,
        monitor,
        search,
        assistant,
        certificates: certificates.into(),
        connections,
        edits,
        encrypted,
        has_vaults: auth.vault().is_some(),
    };
    let (router, openapi) = routes::router(&auth).split_for_parts();
    #[cfg(feature = "docs")]
    let router = if state.config.environment.is_local() {
        router.merge(routes::docs::router(openapi))
    } else {
        router
    };
    #[cfg(not(feature = "docs"))]
    drop(openapi);

    // `layer` wraps everything added before it, so the last layer is the outermost.
    let api = router
        .method_not_allowed_fallback(method_not_allowed)
        .fallback(not_found)
        .layer(catch_panics())
        .layer(cors(cors_options))
        .layer(from_fn(request_logger))
        .layer(from_fn(request_id))
        .layer(from_fn(security_headers))
        .with_state(state);
    Apps {
        api,
        wopi,
        browser_editor,
    }
}
