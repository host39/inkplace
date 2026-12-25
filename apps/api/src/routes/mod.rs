//! Route modules. Each exposes `router()` with its OpenAPI-documented handlers; mount it here.

pub mod assistant;
pub mod browser_editor;
pub mod connections;
#[cfg(feature = "docs")]
pub mod docs;
pub mod documents;
pub mod edits;
pub mod encryption;
pub mod health;
pub mod server;
pub mod wopi;

use axum::middleware::from_fn;
use inkspace_contracts::ErrorResponse;
use inkspace_middleware::deadline;
use rsauth::RsAuth;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::config::AppState;

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Inkspace API",
        version = "0.0.0",
        description = "Documents, spreadsheets and presentations from every place they live in."
    ),
    tags(
        (name = "documents", description = "Sources and the documents in them"),
        (name = "connections", description = "Accounts on Nextcloud and OxiCloud servers"),
        (name = "edits", description = "Documents that are open in the editor"),
        (name = "encryption", description = "Inkspace Storage of accounts that are encrypted end to end"),
        (name = "assistant", description = "Questions and filters in plain language"),
        (name = "server", description = "What the operator set up"),
        (name = "health", description = "Liveness and readiness checks")
    ),
    components(schemas(ErrorResponse))
)]
pub struct ApiDoc;

/// Every documented route, collected into one router plus the OpenAPI document.
pub fn router(auth: &RsAuth) -> OpenApiRouter<AppState> {
    let quick = documents::router()
        .merge(connections::router())
        .merge(edits::router())
        .merge(encryption::router())
        .merge(assistant::router())
        .merge(server::router())
        .route_layer(auth.guard())
        // Outside the guard, because the guard waits for the body.
        .layer(from_fn(deadline));
    let slow = edits::transfers()
        .merge(assistant::answers())
        .route_layer(auth.guard());
    // Files are too large for the guard to read. Their handlers check the session again at the end
    // and limit how long the other side may be silent.
    let files = documents::transfers()
        .merge(encryption::transfers())
        .route_layer(auth.guard().stream());
    let accounts = auth.router().layer(from_fn(deadline));
    // utoipa fills `info.license` from the workspace `license` in Cargo.toml.
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::router().layer(from_fn(deadline)))
        .nest("/api", accounts.merge(quick).merge(slow).merge(files))
}
