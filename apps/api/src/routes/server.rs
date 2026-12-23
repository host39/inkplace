//! What the operator set up, for the settings pages.

use axum::Json;
use axum::extract::State;
use inkspace_contracts::{
    CertificateDto, DetailsResponse, EditorStatusDto, ErrorResponse, ListResponse,
};
use inkspace_core::DomainError;
use inkspace_middleware::HttpError;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::SignedIn;
use crate::helpers::convert;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(editor))
        .routes(routes!(certificates))
}

/// Whether the document server answers, and what it opens
#[utoipa::path(
    get,
    path = "/editor",
    tag = "server",
    responses((status = OK, body = DetailsResponse<EditorStatusDto>))
)]
async fn editor(
    State(state): State<AppState>,
    SignedIn(_): SignedIn,
) -> Json<DetailsResponse<EditorStatusDto>> {
    Json(DetailsResponse {
        data: convert::editor(state.edits.editor().await),
    })
}

/// Certificates the operator trusts for single servers
#[utoipa::path(
    get,
    path = "/certificates",
    tag = "server",
    responses(
        (status = OK, body = ListResponse<CertificateDto>),
        (status = FORBIDDEN, description = "Only for administrators", body = ErrorResponse)
    )
)]
async fn certificates(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
) -> Result<Json<ListResponse<CertificateDto>>, HttpError> {
    if !caller.is_admin {
        return Err(DomainError::forbidden("Only administrators can see certificates.").into());
    }
    Ok(Json(ListResponse {
        items: state.certificates.to_vec(),
        total: state.certificates.len() as u64,
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};

    use crate::helpers::testing::{Server, register};

    #[tokio::test]
    async fn describes_the_editor() {
        let server = Server::start().await;
        let response = server.owner(Method::GET, "/api/editor", "").await;
        assert_eq!(response.status, StatusCode::OK, "{}", response.text);
        let editor = &response.body["data"];
        assert_eq!(editor["isConnected"], true);
        assert_eq!(editor["address"], "https://office.example");
        assert_eq!(editor["editable"][0], "docx");
    }

    #[tokio::test]
    async fn only_administrators_see_certificates() {
        let server = Server::start().await;
        let uri = "/api/certificates";
        let response = server.owner(Method::GET, uri, "").await;
        assert_eq!(response.body["items"][0]["issuer"], "CN=Home CA");
        let member = register(&server.app, "member").await;
        let refused = server.with(&member, Method::GET, uri, "").await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }
}
