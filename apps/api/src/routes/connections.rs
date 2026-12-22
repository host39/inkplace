//! Accounts on Nextcloud and OxiCloud servers.

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use inkspace_contracts::{
    CloudServerDto, ConnectRequest, ConnectionDto, DetailsResponse, ErrorResponse,
    FinishSignInRequest, ListResponse, PollSignInRequest, SignInResult, StartSignInRequest,
    StartedSignInDto,
};
use inkspace_core::{AppPassword, SignInOutcome};
use inkspace_middleware::{HttpError, JsonBody, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::SignedIn;
use crate::helpers::convert;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_servers))
        .routes(routes!(list_connections, connect))
        .routes(routes!(disconnect))
        .routes(routes!(start_sign_in))
        .routes(routes!(poll_sign_in))
        .routes(routes!(finish_sign_in))
}

/// The servers the operator listed
#[utoipa::path(
    get,
    path = "/servers",
    tag = "connections",
    responses((status = OK, body = ListResponse<CloudServerDto>))
)]
async fn list_servers(
    State(state): State<AppState>,
    SignedIn(_): SignedIn,
) -> Json<ListResponse<CloudServerDto>> {
    let servers = state.connections.servers();
    Json(ListResponse {
        items: servers.iter().map(convert::server).collect(),
        total: servers.len() as u64,
    })
}

/// The accounts the caller connected
#[utoipa::path(
    get,
    path = "/connections",
    tag = "connections",
    responses((status = OK, body = ListResponse<ConnectionDto>))
)]
async fn list_connections(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
) -> Result<Json<ListResponse<ConnectionDto>>, HttpError> {
    let connections = state.connections.list(&caller).await?;
    Ok(Json(ListResponse {
        total: connections.len() as u64,
        items: connections.into_iter().map(convert::connection).collect(),
    }))
}

/// Connect with an app password
///
/// Use an app password made for Inkspace, never the password of the account.
#[utoipa::path(
    post,
    path = "/connections",
    tag = "connections",
    request_body = ConnectRequest,
    responses(
        (status = CREATED, body = DetailsResponse<ConnectionDto>),
        (status = NOT_FOUND, description = "No such server", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "The server does not accept them (`APP_PASSWORD_REFUSED`)", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "The server does not answer (`SOURCE_UNAVAILABLE`)", body = ErrorResponse)
    )
)]
async fn connect(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<ConnectRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<ConnectionDto>>), HttpError> {
    let password = AppPassword {
        username: request.username,
        password: request.password,
    };
    let connection = state
        .connections
        .connect(&caller, &request.server_id, password)
        .await?;
    let data = convert::connection(connection);
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

/// Disconnect an account
///
/// Deletes the stored credential and revokes it on the server.
#[utoipa::path(
    delete,
    path = "/connections/{id}",
    tag = "connections",
    params(("id" = Uuid, Path)),
    responses(
        (status = NO_CONTENT),
        (status = NOT_FOUND, description = "No such connection", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`CONNECTION_IN_USE`: a document is open or has unsaved changes", body = ErrorResponse)
    )
)]
async fn disconnect(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.edits.disconnect(&caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Start to sign in on a server
#[utoipa::path(
    post,
    path = "/connections/sign-in",
    tag = "connections",
    request_body = StartSignInRequest,
    responses(
        (status = OK, body = DetailsResponse<StartedSignInDto>),
        (status = NOT_FOUND, description = "No such server", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`OAUTH_NOT_SET_UP`", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "The server does not answer", body = ErrorResponse)
    )
)]
async fn start_sign_in(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<StartSignInRequest>,
) -> Result<Json<DetailsResponse<StartedSignInDto>>, HttpError> {
    let method = convert::sign_in_method(request.method);
    let started = state
        .connections
        .start(&caller, &request.server_id, method)
        .await?;
    Ok(Json(DetailsResponse {
        data: convert::started(started),
    }))
}

/// Ask whether the person has agreed on their server
#[utoipa::path(
    post,
    path = "/connections/sign-in/poll",
    tag = "connections",
    request_body = PollSignInRequest,
    responses(
        (status = OK, body = DetailsResponse<SignInResult>),
        (status = BAD_REQUEST, description = "`SIGN_IN_NOT_FOUND`: expired, or started by someone else", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`SIGN_IN_REFUSED`", body = ErrorResponse)
    )
)]
async fn poll_sign_in(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<PollSignInRequest>,
) -> Result<Json<DetailsResponse<SignInResult>>, HttpError> {
    let connection = match state.connections.poll(&caller, &request.ticket).await? {
        SignInOutcome::Pending => None,
        SignInOutcome::Connected(connection) => Some(convert::connection(connection)),
    };
    Ok(Json(DetailsResponse {
        data: SignInResult { connection },
    }))
}

/// Finish an OAuth2 sign-in with the code from the server
#[utoipa::path(
    post,
    path = "/connections/sign-in/finish",
    tag = "connections",
    request_body = FinishSignInRequest,
    responses(
        (status = CREATED, body = DetailsResponse<ConnectionDto>),
        (status = BAD_REQUEST, description = "`SIGN_IN_NOT_FOUND`: expired, or started by someone else", body = ErrorResponse)
    )
)]
async fn finish_sign_in(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<FinishSignInRequest>,
) -> Result<(StatusCode, Json<DetailsResponse<ConnectionDto>>), HttpError> {
    let connection = state
        .connections
        .finish(&caller, &request.state, &request.code)
        .await?;
    let data = convert::connection(connection);
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}
