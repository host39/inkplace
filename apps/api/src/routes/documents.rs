//! Sources and the documents in them.

use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use inkspace_contracts::{
    DetailsResponse, DocumentKindDto, DocumentsDto, EntryDto, ErrorResponse, ListResponse,
    ResolveLinkRequest, SourceDto,
};
use inkspace_core::{DocumentFilter, DocumentPath, SourceId};
use inkspace_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::SignedIn;
use crate::helpers::{convert, transfer};

const DEFAULT_LIMIT: usize = 50;
const MAX_LIMIT: usize = 200;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list_sources))
        .routes(routes!(list_documents))
        .routes(routes!(list_entries))
        .routes(routes!(resolve_link))
}

pub fn transfers() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(download, upload, delete_document))
}

/// The places documents live in
#[utoipa::path(
    get,
    path = "/sources",
    tag = "documents",
    responses((status = OK, body = ListResponse<SourceDto>))
)]
async fn list_sources(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
) -> Result<Json<ListResponse<SourceDto>>, HttpError> {
    let sources = state.library.sources(&caller).await?;
    let items: Vec<_> = sources.into_iter().map(convert::source).collect();
    Ok(Json(ListResponse {
        total: items.len() as u64,
        items,
    }))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct DocumentsQuery {
    /// Only this source. Every source when absent.
    source: Option<String>,
    /// Only this kind.
    kind: Option<DocumentKindDto>,
    /// Part of the file name.
    query: Option<String>,
    /// At most 200. 50 when absent.
    limit: Option<usize>,
}

/// The newest documents across sources
///
/// A source that does not answer is reported in `sources` and does not hide the others.
#[utoipa::path(
    get,
    path = "/documents",
    tag = "documents",
    params(DocumentsQuery),
    responses(
        (status = OK, body = DetailsResponse<DocumentsDto>),
        (status = NOT_FOUND, description = "No such source", body = ErrorResponse)
    )
)]
async fn list_documents(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    QueryParams(query): QueryParams<DocumentsQuery>,
) -> Result<Json<DetailsResponse<DocumentsDto>>, HttpError> {
    let source = query.source.as_deref().map(SourceId::parse).transpose()?;
    let filter = DocumentFilter {
        kind: query.kind.map(convert::document_kind),
        name: query
            .query
            .map(|name| name.trim().to_owned())
            .filter(|name| !name.is_empty()),
        limit: query.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT),
    };
    let listing = state
        .library
        .documents(&caller, source.as_ref(), &filter)
        .await?;
    Ok(Json(DetailsResponse {
        data: convert::listing(listing),
    }))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct PathQuery {
    /// Names joined with `/`. Empty for the source itself.
    #[serde(default)]
    path: String,
}

/// The folders and documents in a folder
#[utoipa::path(
    get,
    path = "/sources/{source}/entries",
    tag = "documents",
    params(("source" = String, Path), PathQuery),
    responses(
        (status = OK, body = ListResponse<EntryDto>),
        (status = NOT_FOUND, description = "No such source or folder", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "The source does not answer", body = ErrorResponse)
    )
)]
async fn list_entries(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(source): PathParams<String>,
    QueryParams(query): QueryParams<PathQuery>,
) -> Result<Json<ListResponse<EntryDto>>, HttpError> {
    let source = SourceId::parse(&source)?;
    let folder = DocumentPath::parse(&query.path)?;
    let entries = state.library.browse(&caller, &source, &folder).await?;
    let items: Vec<_> = entries
        .into_iter()
        .map(|entry| convert::entry(&source, entry))
        .collect();
    Ok(Json(ListResponse {
        total: items.len() as u64,
        items,
    }))
}

/// The content of a document
#[utoipa::path(
    get,
    path = "/sources/{source}/content",
    tag = "documents",
    params(("source" = String, Path), PathQuery),
    responses(
        (status = OK, description = "The file", content_type = "application/octet-stream"),
        (status = NOT_FOUND, description = "No such source or document", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "The source does not answer", body = ErrorResponse)
    )
)]
async fn download(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(source): PathParams<String>,
    QueryParams(query): QueryParams<PathQuery>,
) -> Result<Response, HttpError> {
    let source = SourceId::parse(&source)?;
    let path = DocumentPath::parse(&query.path)?;
    let file = state.library.read(&caller, &source, &path).await?;
    let name = format!(
        "attachment; filename*=UTF-8''{}",
        utf8_percent_encode(path.name(), NON_ALPHANUMERIC)
    );
    let headers = [
        (CONTENT_TYPE, "application/octet-stream".to_owned()),
        (CONTENT_DISPOSITION, name),
    ];
    Ok((headers, Body::from_stream(file.content)).into_response())
}

/// Store a new document
///
/// The body is the file. An empty one makes a blank document, which the editor fills when it is
/// opened. Never replaces a file.
#[utoipa::path(
    put,
    path = "/sources/{source}/content",
    tag = "documents",
    params(("source" = String, Path), PathQuery),
    request_body(content_type = "application/octet-stream"),
    responses(
        (status = CREATED, body = DetailsResponse<EntryDto>),
        (status = FORBIDDEN, description = "The source is read only", body = ErrorResponse),
        (status = LENGTH_REQUIRED, description = "Without Content-Length", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`ENTRY_EXISTS`, `FILE_TOO_LARGE` or `NOT_A_DOCUMENT`", body = ErrorResponse)
    )
)]
async fn upload(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(source): PathParams<String>,
    QueryParams(query): QueryParams<PathQuery>,
    headers: HeaderMap,
    body: Body,
) -> Result<(StatusCode, Json<DetailsResponse<EntryDto>>), HttpError> {
    let source = SourceId::parse(&source)?;
    let path = DocumentPath::parse(&query.path)?;
    let size: u64 = headers
        .get(CONTENT_LENGTH)
        .and_then(|size| size.to_str().ok()?.parse().ok())
        .ok_or_else(|| {
            HttpError::status(
                StatusCode::LENGTH_REQUIRED,
                "The size of the file is missing (Content-Length).",
                "LENGTH_REQUIRED",
            )
        })?;
    let content = transfer::content(body);
    let entry = state
        .library
        .add(&caller, &source, &path, content, size)
        .await?;
    let data = convert::entry(&source, entry);
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

/// Delete a document of My files
///
/// Files in other sources are deleted where they live.
#[utoipa::path(
    delete,
    path = "/sources/{source}/content",
    tag = "documents",
    params(("source" = String, Path), PathQuery),
    responses(
        (status = NO_CONTENT),
        (status = FORBIDDEN, description = "Not in My files", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such document", body = ErrorResponse)
    )
)]
async fn delete_document(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(source): PathParams<String>,
    QueryParams(query): QueryParams<PathQuery>,
) -> Result<StatusCode, HttpError> {
    let source = SourceId::parse(&source)?;
    let path = DocumentPath::parse(&query.path)?;
    state.library.delete(&caller, &source, &path).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The document a pasted link points to
#[utoipa::path(
    post,
    path = "/links",
    tag = "documents",
    request_body = ResolveLinkRequest,
    responses(
        (status = OK, body = DetailsResponse<EntryDto>),
        (status = UNPROCESSABLE_ENTITY, description = "`LINK_NOT_RECOGNIZED`, `LINK_NOT_FOUND`, `NOT_CONNECTED`, `PUBLIC_LINK` or `NOT_A_DOCUMENT`", body = ErrorResponse),
        (status = SERVICE_UNAVAILABLE, description = "The source does not answer", body = ErrorResponse)
    )
)]
async fn resolve_link(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    JsonBody(request): JsonBody<ResolveLinkRequest>,
) -> Result<Json<DetailsResponse<EntryDto>>, HttpError> {
    let found = state.library.resolve(&caller, &request.url).await?;
    Ok(Json(DetailsResponse {
        data: convert::found(found),
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::{Method, StatusCode};
    use serde_json::json;

    use crate::helpers::testing::{Server, get, register, request, send};

    #[tokio::test]
    async fn needs_a_session() {
        let server = Server::start().await;
        for uri in [
            "/api/sources",
            "/api/documents",
            "/api/sources/my-files/entries",
            "/api/sources/team/content?path=a.docx",
            "/api/servers",
            "/api/connections",
            "/api/edits",
        ] {
            let response = get(server.app.clone(), uri).await;
            assert_eq!(response.status, StatusCode::UNAUTHORIZED, "{uri}");
        }
    }

    #[tokio::test]
    async fn people_see_their_own_files_and_open_folders() {
        let server = Server::start().await;
        let member = register(&server.app, "member").await;
        server.write("team/plan.docx", "one");
        server.write("archive/old.docx", "one");
        let put = "/api/sources/my-files/content?path=notes.docx";
        let stored = server.with(&member, Method::PUT, put, "").await;
        assert_eq!(stored.status, StatusCode::LENGTH_REQUIRED);
        let mut request = request(Method::PUT, put, Some(&member), "mine");
        request.headers_mut().insert("content-length", 4.into());
        let stored = send(server.app.clone(), request).await;
        assert_eq!(stored.status, StatusCode::CREATED, "{}", stored.text);
        assert_eq!(stored.body["data"]["sourceId"], "my-files");
        assert_eq!(stored.body["data"]["kind"], "document");

        for (session, expected) in [
            (&member, vec!["notes.docx", "plan.docx"]),
            (&server.owner, vec!["old.docx", "plan.docx"]),
        ] {
            let found = server
                .with(session, Method::GET, "/api/documents", "")
                .await;
            assert_eq!(found.status, StatusCode::OK, "{}", found.text);
            let documents = found.body["data"]["documents"].as_array().expect("a list");
            let mut names: Vec<_> = documents
                .iter()
                .map(|document| document["name"].as_str().expect("a name"))
                .collect();
            names.sort_unstable();
            assert_eq!(names, expected);
        }
        let hidden = "/api/sources/archive/content?path=old.docx";
        let refused = server.with(&member, Method::GET, hidden, "").await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn downloads_are_never_shown_as_pages() {
        let server = Server::start().await;
        server.write("team/a \u{fc}.docx", "<script>");
        let uri = "/api/sources/team/content?path=a%20%C3%BC.docx";
        let file = server.owner(Method::GET, uri, "").await;
        assert_eq!(file.status, StatusCode::OK);
        assert_eq!(file.text, "<script>");
        assert_eq!(file.headers["content-type"], "application/octet-stream");
        assert_eq!(
            file.headers["content-disposition"],
            "attachment; filename*=UTF-8''a%20%C3%BC%2Edocx"
        );
        assert_eq!(file.headers["x-content-type-options"], "nosniff");
    }

    #[tokio::test]
    async fn refuses_paths_outside_the_source_and_read_only_folders() {
        let server = Server::start().await;
        for path in ["../archive/old.docx", "/etc/passwd.docx", "a/../b.docx"] {
            let uri = format!("/api/sources/team/content?path={path}");
            let refused = server.owner(Method::GET, &uri, "").await;
            assert_eq!(refused.status, StatusCode::BAD_REQUEST, "{path}");
        }
        for (uri, status) in [
            (
                "/api/sources/archive/content?path=a.docx",
                StatusCode::FORBIDDEN,
            ),
            (
                "/api/sources/team/content?path=a.exe",
                StatusCode::UNPROCESSABLE_ENTITY,
            ),
        ] {
            let mut request = request(Method::PUT, uri, Some(&server.owner), "one");
            request.headers_mut().insert("content-length", 3.into());
            assert_eq!(send(server.app.clone(), request).await.status, status);
        }
        let delete = "/api/sources/team/content?path=a.docx";
        let refused = server.owner(Method::DELETE, delete, "").await;
        assert_eq!(refused.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn opens_links_after_connecting() {
        let server = Server::start().await;
        server.cloud.files.put("plan.docx", "one");
        let link = json!({ "url": "https://cloud.example/f/plan.docx" }).to_string();
        let resolve = async || server.owner(Method::POST, "/api/links", link.clone()).await;
        let refused = resolve().await;
        assert_eq!(refused.status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(refused.body["code"], "NOT_CONNECTED");

        let login = json!({ "serverId": "cloud", "username": "ada", "password": "app-password" });
        let connected = server
            .owner(Method::POST, "/api/connections", login.to_string())
            .await;
        assert_eq!(connected.status, StatusCode::CREATED, "{}", connected.text);
        assert!(!connected.text.contains("app-password"));
        let id = connected.body["data"]["id"].as_str().expect("an id");
        let found = resolve().await;
        assert_eq!(found.status, StatusCode::OK, "{}", found.text);
        assert_eq!(found.body["data"]["sourceId"], id);
        assert_eq!(found.body["data"]["path"], "plan.docx");

        let uri = format!("/api/connections/{id}");
        let member = register(&server.app, "member").await;
        let refused = server.with(&member, Method::DELETE, &uri, "").await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND);
        let gone = server.owner(Method::DELETE, &uri, "").await;
        assert_eq!(gone.status, StatusCode::NO_CONTENT);
        assert_eq!(resolve().await.body["code"], "NOT_CONNECTED");
    }
}
