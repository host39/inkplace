//! Documents that are open in the editor.

use axum::Json;
use axum::extract::State;
use inkspace_contracts::{
    DetailsResponse, EditDto, ErrorResponse, ListResponse, OpenEditDto, OpenEditRequest,
    ResolveEditRequest,
};
use inkspace_core::{DocumentPath, SourceId};
use inkspace_middleware::{HttpError, JsonBody, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::SignedIn;
use crate::helpers::convert;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_unsaved, open))
        .routes(routes!(get))
}

pub fn transfers() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(resolve))
}

/// Open a document in the editor
///
/// Saves go to the same file. Without the right to change it, or while someone else is editing it,
/// the document opens read only.
#[utoipa::path(
    post,
    path = "/edits",
    tag = "edits",
    request_body = OpenEditRequest,
    responses(
        (status = OK, body = DetailsResponse<OpenEditDto>),
        (status = NOT_FOUND, description = "No such source or document", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`NOT_A_DOCUMENT`", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "The source or the editor does not answer", body = ErrorResponse)
    )
)]
async fn open(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<OpenEditRequest>,
) -> Result<Json<DetailsResponse<OpenEditDto>>, HttpError> {
    let source = SourceId::parse(&request.source_id)?;
    let path = DocumentPath::parse(&request.path)?;
    let open = state.edits.open(&caller, &source, &path).await?;
    Ok(Json(DetailsResponse {
        data: convert::open_edit(open),
    }))
}

/// Documents with changes that wait, or that went to a copy in the last week
#[utoipa::path(
    get,
    path = "/edits",
    tag = "edits",
    responses((status = OK, body = ListResponse<EditDto>))
)]
async fn list_unsaved(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
) -> Result<Json<ListResponse<EditDto>>, HttpError> {
    let edits = state.edits.list_unsaved(&caller).await?;
    Ok(Json(ListResponse {
        items: edits.iter().map(convert::edit).collect(),
        total: edits.len() as u64,
    }))
}

/// Where a document is saved, and whether changes wait
#[utoipa::path(
    get,
    path = "/edits/{id}",
    tag = "edits",
    params(("id" = Uuid, Path)),
    responses(
        (status = OK, body = DetailsResponse<EditDto>),
        (status = NOT_FOUND, body = ErrorResponse)
    )
)]
async fn get(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<DetailsResponse<EditDto>>, HttpError> {
    let edit = state.edits.get(&caller, id).await?;
    Ok(Json(DetailsResponse {
        data: convert::edit(&edit),
    }))
}

/// Decide about changes that could not be saved
///
/// Without a decision they go to a copy next to the file a few minutes after the editor closed.
#[utoipa::path(
    post,
    path = "/edits/{id}/resolve",
    tag = "edits",
    params(("id" = Uuid, Path)),
    request_body = ResolveEditRequest,
    responses(
        (status = OK, body = DetailsResponse<EditDto>),
        (status = NOT_FOUND, body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`NOTHING_UNSAVED`", body = ErrorResponse)
    )
)]
async fn resolve(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(id): PathParams<Uuid>,
    JsonBody(request): JsonBody<ResolveEditRequest>,
) -> Result<Json<DetailsResponse<EditDto>>, HttpError> {
    let choice = convert::conflict_choice(request.choice);
    let edit = state.edits.resolve(&caller, id, choice).await?;
    Ok(Json(DetailsResponse {
        data: convert::edit(&edit),
    }))
}
