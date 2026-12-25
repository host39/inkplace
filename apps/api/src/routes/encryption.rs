//! Inkspace Storage of accounts that are encrypted end to end.

use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use inkspace_contracts::{
    DetailsResponse, EncryptedContentDto, EncryptedFileDto, EncryptionDto, EntryDto, ErrorResponse,
    ListResponse, SaveEncryptedFileRequest,
};
use inkspace_core::{DocumentPath, DomainError, SealedRecord, SourceId};
use inkspace_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::{Session, SignedIn};
use crate::helpers::{convert, transfer};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(describe))
        .routes(routes!(list))
        .routes(routes!(save, delete))
}

/// Mount these behind a guard that streams.
pub fn transfers() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(receive))
        .routes(routes!(read))
        .routes(routes!(restore))
}

/// What this server offers for end-to-end encryption
#[utoipa::path(
    get,
    path = "/encryption",
    tag = "encryption",
    responses((status = OK, body = DetailsResponse<EncryptionDto>))
)]
async fn describe(State(state): State<AppState>) -> Json<DetailsResponse<EncryptionDto>> {
    let browser_editor = state.config.browser_editor.as_ref();
    Json(DetailsResponse {
        data: EncryptionDto {
            is_available: state.has_vaults,
            editor_url: browser_editor.map(|editor| editor.public_url.to_string()),
        },
    })
}

/// The encrypted files of the person
#[utoipa::path(
    get,
    path = "/encrypted-files",
    tag = "encryption",
    responses((status = OK, body = ListResponse<EncryptedFileDto>))
)]
async fn list(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
) -> Result<Json<ListResponse<EncryptedFileDto>>, HttpError> {
    let files = state.encrypted.list(&caller).await?;
    let items: Vec<_> = files.into_iter().map(convert::encrypted_file).collect();
    Ok(Json(ListResponse {
        total: items.len() as u64,
        items,
    }))
}

/// Send the content of a file before the file itself
///
/// Content that no file gets is deleted after an hour.
#[utoipa::path(
    post,
    path = "/encrypted-content",
    tag = "encryption",
    request_body(content_type = "application/octet-stream"),
    responses(
        (status = CREATED, body = DetailsResponse<EncryptedContentDto>),
        (status = UNPROCESSABLE_ENTITY, description = "`FILE_TOO_LARGE`", body = ErrorResponse)
    )
)]
async fn receive(
    State(state): State<AppState>,
    session: Session,
    body: Body,
) -> Result<(StatusCode, Json<DetailsResponse<EncryptedContentDto>>), HttpError> {
    let content = transfer::content_of(&session, body);
    let stored = state.encrypted.receive(content).await;
    let id = transfer::outcome(&session, stored).await?;
    let data = EncryptedContentDto {
        content_id: id.to_string(),
    };
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

/// Save a new file, or the next version of one
///
/// Until this succeeds, the file keeps its earlier version.
#[utoipa::path(
    put,
    path = "/encrypted-files/{id}",
    tag = "encryption",
    params(("id" = Uuid, Path)),
    request_body = SaveEncryptedFileRequest,
    responses(
        (status = OK, body = DetailsResponse<EncryptedFileDto>),
        (status = NOT_FOUND, description = "No such file or content", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`ENTRY_CHANGED`, `DOCUMENT_IN_USE`, `ENCRYPTION_OFF` or `ENCRYPTION_KEY_REPLACED`", body = ErrorResponse)
    )
)]
async fn save(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(id): PathParams<Uuid>,
    JsonBody(request): JsonBody<SaveEncryptedFileRequest>,
) -> Result<Json<DetailsResponse<EncryptedFileDto>>, HttpError> {
    let content_id = Uuid::parse_str(&request.content_id)
        .map_err(|_| DomainError::not_found("Content", &request.content_id))?;
    let replaces = request
        .replaces
        .as_deref()
        .map(DocumentPath::parse)
        .transpose()?;
    let record = SealedRecord {
        kid: request.kid,
        sealed: request.sealed,
    };
    let file = state
        .encrypted
        .save(
            &caller,
            id,
            request.revision,
            content_id,
            record,
            replaces.as_ref(),
        )
        .await?;
    Ok(Json(DetailsResponse {
        data: convert::encrypted_file(file),
    }))
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct RevisionQuery {
    revision: i64,
}

/// The encrypted content of a file
#[utoipa::path(
    get,
    path = "/encrypted-files/{id}/content",
    tag = "encryption",
    params(("id" = Uuid, Path), RevisionQuery),
    responses(
        (status = OK, description = "The content", content_type = "application/octet-stream"),
        (status = NOT_FOUND, description = "No such file", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`ENTRY_CHANGED`", body = ErrorResponse)
    )
)]
async fn read(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<RevisionQuery>,
) -> Result<Response, HttpError> {
    let content = state.encrypted.read(&caller, id, query.revision).await?;
    let headers = [(CONTENT_TYPE, "application/octet-stream")];
    Ok((headers, Body::from_stream(content)).into_response())
}

/// Delete an encrypted file
#[utoipa::path(
    delete,
    path = "/encrypted-files/{id}",
    tag = "encryption",
    params(("id" = Uuid, Path), RevisionQuery),
    responses(
        (status = NO_CONTENT),
        (status = NOT_FOUND, description = "No such file", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`ENTRY_CHANGED`", body = ErrorResponse)
    )
)]
async fn delete(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<RevisionQuery>,
) -> Result<StatusCode, HttpError> {
    state.encrypted.delete(&caller, id, query.revision).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
struct RestoreQuery {
    revision: i64,
    /// Where the file goes in Inkspace Storage.
    path: String,
}

/// Turn an encrypted file into a plain one
///
/// For a person who turns encryption off. The body is the opened content.
#[utoipa::path(
    post,
    path = "/encrypted-files/{id}/restore",
    tag = "encryption",
    params(("id" = Uuid, Path), RestoreQuery),
    request_body(content_type = "application/octet-stream"),
    responses(
        (status = OK, body = DetailsResponse<EntryDto>),
        (status = NOT_FOUND, description = "No such file", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "`ENTRY_CHANGED` or `ENTRY_EXISTS`", body = ErrorResponse)
    )
)]
async fn restore(
    State(state): State<AppState>,
    SignedIn(caller): SignedIn,
    session: Session,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<RestoreQuery>,
    headers: HeaderMap,
    body: Body,
) -> Result<Json<DetailsResponse<EntryDto>>, HttpError> {
    let path = DocumentPath::parse(&query.path)?;
    let size = transfer::size(&headers)?;
    let content = transfer::content_of(&session, body);
    let stored = state
        .encrypted
        .restore(&caller, id, query.revision, &path, content, size)
        .await;
    let entry = transfer::outcome(&session, stored).await?;
    Ok(Json(DetailsResponse {
        data: convert::entry(&SourceId::my_files(), entry),
    }))
}

#[cfg(test)]
mod tests {
    use std::convert::Infallible;

    use axum::body::Body;
    use axum::http::{Method, StatusCode};
    use futures_util::{StreamExt, stream};
    use rsauth::vault::{Keys, OsRandom, RecoveryKey, new_id};
    use serde_json::{Value, json};
    use uuid::Uuid;

    use crate::helpers::testing::{Server, TestResponse, register, request, send};

    const MINE: &str = "/api/sources/my-files/content?path=plan.docx";

    async fn encrypt(server: &Server) -> String {
        let keys = Keys::generate(&mut OsRandom);
        let recovery_key = RecoveryKey::generate(&mut OsRandom);
        let id = new_id(&mut OsRandom);
        let slot = keys
            .recovery(&mut OsRandom, &id, "Recovery Key", &recovery_key)
            .expect("wrapped");
        let vault = keys.create(vec![slot], 1).expect("sealed");
        let vault = serde_json::to_string(&vault).expect("json");
        let created = server.owner(Method::POST, "/api/auth/vault", vault).await;
        assert!(created.status.is_success(), "{}", created.text);
        keys.kid().to_string()
    }

    async fn send_sized(server: &Server, method: Method, uri: &str, body: &str) -> TestResponse {
        let mut request = request(method, uri, Some(&server.owner), body.to_owned());
        request
            .headers_mut()
            .insert("content-length", body.len().into());
        send(server.app.clone(), request).await
    }

    async fn receive(server: &Server, content: &str) -> Value {
        let uri = "/api/encrypted-content";
        let received = server.owner(Method::POST, uri, content.to_owned()).await;
        assert_eq!(received.status, StatusCode::CREATED, "{}", received.text);
        received.body["data"]["contentId"].clone()
    }

    async fn save(server: &Server, id: Uuid, body: Value) -> TestResponse {
        let uri = format!("/api/encrypted-files/{id}");
        server.owner(Method::PUT, &uri, body.to_string()).await
    }

    async fn read(server: &Server, id: Uuid, revision: i64) -> TestResponse {
        let uri = format!("/api/encrypted-files/{id}/content?revision={revision}");
        server.owner(Method::GET, &uri, "").await
    }

    #[tokio::test]
    async fn an_account_keeps_only_what_its_key_sealed() {
        let server = Server::start().await;
        let id = Uuid::new_v4();
        let content = receive(&server, "sealed").await;
        let file = |kid: &str| json!({ "contentId": content, "kid": kid, "sealed": "name" });
        let refused = save(&server, id, file("a-key")).await;
        assert_eq!(refused.body["code"], "ENCRYPTION_OFF", "{}", refused.text);

        let kid = encrypt(&server).await;
        let refused = save(&server, id, file("a-key")).await;
        assert_eq!(refused.body["code"], "ENCRYPTION_KEY_REPLACED");
        let refused = send_sized(&server, Method::PUT, MINE, "plain").await;
        assert_eq!(refused.body["code"], "ENCRYPTION_REQUIRED");
        assert_eq!(save(&server, id, file(&kid)).await.status, StatusCode::OK);
        assert_eq!(read(&server, id, 1).await.text, "sealed");

        let member = register(&server.app, "member").await;
        let list = "/api/encrypted-files";
        let theirs = server.with(&member, Method::GET, list, "").await;
        assert_eq!(theirs.body["total"], 0);
        let uri = format!("/api/encrypted-files/{id}/content?revision=1");
        let hidden = server.with(&member, Method::GET, &uri, "").await;
        assert_eq!(hidden.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn a_save_never_replaces_a_version_that_the_browser_has_not_seen() {
        let server = Server::start().await;
        let kid = encrypt(&server).await;
        let id = Uuid::new_v4();
        let file = |content: &Value, revision: Option<i64>| json!({ "contentId": content, "kid": kid, "sealed": "name", "revision": revision });
        let one = receive(&server, "one").await;
        let two = receive(&server, "two").await;
        let three = receive(&server, "three").await;
        assert_eq!(
            save(&server, id, file(&one, None)).await.body["data"]["revision"],
            1
        );
        assert_eq!(
            save(&server, id, file(&two, Some(1))).await.body["data"]["revision"],
            2
        );
        for revision in [None, Some(1), Some(3)] {
            let refused = save(&server, id, file(&three, revision)).await;
            assert_eq!(refused.body["code"], "ENTRY_CHANGED", "{revision:?}");
        }
        assert_eq!(read(&server, id, 2).await.text, "two");
        assert_eq!(read(&server, id, 1).await.body["code"], "ENTRY_CHANGED");
        let reused = save(&server, id, file(&one, Some(2))).await;
        assert_eq!(
            reused.status,
            StatusCode::NOT_FOUND,
            "deleted with its version"
        );

        let uri = format!("/api/encrypted-files/{id}?revision=2");
        let deleted = server.owner(Method::DELETE, &uri, "").await;
        assert_eq!(deleted.status, StatusCode::NO_CONTENT);
        let left = server
            .disk
            .path()
            .join("encrypted")
            .read_dir()
            .expect("folder");
        assert_eq!(left.count(), 1, "only what no file got yet");
    }

    #[tokio::test]
    async fn files_become_encrypted_and_plain_again() {
        let server = Server::start().await;
        let stored = send_sized(&server, Method::PUT, MINE, "plain").await;
        assert_eq!(stored.status, StatusCode::CREATED);
        let edit = json!({ "sourceId": "my-files", "path": "plan.docx" }).to_string();
        let opened = server.owner(Method::POST, "/api/edits", edit.clone()).await;
        assert_eq!(opened.status, StatusCode::OK, "{}", opened.text);

        let kid = encrypt(&server).await;
        let refused = server.owner(Method::POST, "/api/edits", edit).await;
        assert_eq!(refused.body["code"], "ENCRYPTION_REQUIRED");
        let id = Uuid::new_v4();
        let content = receive(&server, "sealed").await;
        let body = json!({
            "contentId": content, "kid": kid, "sealed": "name", "replaces": "plan.docx",
        });
        assert_eq!(save(&server, id, body).await.status, StatusCode::OK);
        let gone = server.owner(Method::GET, MINE, "").await;
        assert_eq!(gone.status, StatusCode::NOT_FOUND);

        // Another device was encrypting the same file.
        let content = receive(&server, "sealed").await;
        let body = json!({
            "contentId": content, "kid": kid, "sealed": "name", "replaces": "plan.docx",
        });
        let late = save(&server, Uuid::new_v4(), body).await;
        assert_eq!(late.status, StatusCode::NOT_FOUND, "{}", late.text);
        let files = server.owner(Method::GET, "/api/encrypted-files", "").await;
        assert_eq!(files.body["total"], 1);

        let uri = format!("/api/encrypted-files/{id}/restore?revision=1&path=plan.docx");
        let restored = send_sized(&server, Method::POST, &uri, "plain").await;
        assert_eq!(restored.status, StatusCode::OK, "{}", restored.text);
        assert_eq!(server.owner(Method::GET, MINE, "").await.text, "plain");
        assert_eq!(read(&server, id, 1).await.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn files_may_be_larger_than_other_bodies() {
        const TEAM: &str = "/api/sources/team/content?path=plan.docx";
        let server = Server::start().await;
        let large = "a".repeat(3 * 1024 * 1024);
        let kid = encrypt(&server).await;
        let id = Uuid::new_v4();
        let body = json!({ "contentId": receive(&server, &large).await, "kid": kid, "sealed": "" });
        assert_eq!(save(&server, id, body).await.status, StatusCode::OK);
        assert_eq!(read(&server, id, 1).await.text, large);
        let restore = format!("/api/encrypted-files/{id}/restore?revision=1&path=plan.docx");
        for (method, uri, place) in [(Method::PUT, TEAM, TEAM), (Method::POST, &restore, MINE)] {
            let stored = send_sized(&server, method, uri, &large).await;
            assert!(stored.status.is_success(), "{uri}: {}", stored.text);
            assert_eq!(server.owner(Method::GET, place, "").await.text, large);
        }
        let refused = server.owner(Method::POST, "/api/links", large).await;
        assert_eq!(refused.status, StatusCode::PAYLOAD_TOO_LARGE);
    }

    #[tokio::test]
    async fn a_session_that_ends_during_a_transfer_stores_nothing() {
        for (method, route) in [
            (Method::PUT, "/api/sources/team/content?path=plan.docx"),
            (Method::POST, "/api/encrypted-content"),
            (Method::POST, "restore"),
        ] {
            let server = Server::start().await;
            let kid = encrypt(&server).await;
            let id = Uuid::new_v4();
            let content = receive(&server, "sealed").await;
            let body = json!({ "contentId": content, "kid": kid, "sealed": "name" });
            save(&server, id, body).await;
            let uri = match route {
                "restore" => {
                    format!("/api/encrypted-files/{id}/restore?revision=1&path=plan.docx")
                }
                _ => route.to_owned(),
            };

            let logout = request(
                Method::POST,
                "/api/auth/logout",
                Some(&server.owner),
                Body::empty(),
            );
            let app = server.app.clone();
            let start = stream::iter(["one ", "two "]);
            let end = stream::once(async {
                let ended = send(app, logout).await;
                assert!(ended.status.is_success(), "{}", ended.text);
                "three"
            });
            let body = Body::from_stream(start.chain(end).map(Ok::<_, Infallible>));
            let mut held = request(method, &uri, Some(&server.owner), body);
            held.headers_mut().insert("content-length", 13.into());
            let refused = send(server.app.clone(), held).await;
            assert_eq!(refused.status, StatusCode::UNAUTHORIZED, "{uri}");
            assert_eq!(refused.body["code"], "UNAUTHORIZED");

            let count = |folder: &str| {
                let folder = server.disk.path().join(folder);
                folder.read_dir().map_or(0, Iterator::count)
            };
            assert_eq!(count("team"), 0, "{uri}");
            assert_eq!(count("encrypted"), 1, "{uri}");
            for own in server
                .disk
                .path()
                .join("files")
                .read_dir()
                .into_iter()
                .flatten()
            {
                let own = own.expect("a folder").path();
                assert_eq!(own.read_dir().expect("a folder").count(), 0, "{uri}");
            }
        }
    }

    #[tokio::test]
    async fn a_plain_file_stays_while_an_editor_window_works_on_it() {
        let server = Server::start().await;
        send_sized(&server, Method::PUT, MINE, "plain").await;
        let edit = json!({ "sourceId": "my-files", "path": "plan.docx" }).to_string();
        let opened = server.owner(Method::POST, "/api/edits", edit).await;
        let edit = opened.body["data"]["edit"]["id"].as_str().expect("an id");
        let token = opened.body["data"]["accessToken"]
            .as_str()
            .expect("a token");
        let mut lock = request(
            Method::POST,
            &format!("/wopi/files/{edit}?access_token={token}"),
            None,
            "",
        );
        lock.headers_mut()
            .insert("x-wopi-override", "LOCK".parse().expect("header"));
        lock.headers_mut()
            .insert("x-wopi-lock", "window".parse().expect("header"));
        assert_eq!(send(server.wopi.clone(), lock).await.status, StatusCode::OK);

        let kid = encrypt(&server).await;
        let id = Uuid::new_v4();
        let content = receive(&server, "sealed").await;
        let body = json!({
            "contentId": content, "kid": kid, "sealed": "name", "replaces": "plan.docx",
        });
        let refused = save(&server, id, body).await;
        assert_eq!(refused.body["code"], "DOCUMENT_IN_USE", "{}", refused.text);
        assert_eq!(server.owner(Method::GET, MINE, "").await.text, "plain");
    }
}
