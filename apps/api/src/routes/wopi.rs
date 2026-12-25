//! The WOPI endpoints: what the editor calls to load, lock and save a document.
//!
//! They listen on a port of their own that only the editor needs to reach. The path carries the id
//! of the edit and the query the token of the editor window, so neither belongs in a log. See
//! `docs/adr/008-document-hub-and-saving.md`.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{OriginalUri, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use inkspace_core::{
    Caller, DomainError, EditGrant, EditService, LockRequest, LockResult, PutResult,
};
use inkspace_editor::{Proof, WopiEditor};
use inkspace_middleware::{PathParams, QueryParams};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::helpers::transfer;

const LOCK: &str = "x-wopi-lock";
const VERSION: &str = "x-wopi-itemversion";
/// The WOPI rules allow longer locks only when the host says so.
const MAX_LOCK_LENGTH: usize = 1024;
/// Tells Collabora Online that the file was changed elsewhere, so it asks the person what to do.
const CHANGED_ELSEWHERE: u32 = 1010;

#[derive(Clone)]
pub struct WopiState {
    pub edits: Arc<EditService>,
    pub editor: Arc<WopiEditor>,
    /// Where the page with the editor in it comes from.
    pub app_origin: Arc<str>,
}

pub fn router() -> Router<WopiState> {
    Router::new()
        .route("/wopi/files/{id}", get(file_info).post(lock))
        .route("/wopi/files/{id}/contents", get(contents).post(put))
}

/// A failure as WOPI clients expect it: only the status counts.
struct WopiError(StatusCode);

impl IntoResponse for WopiError {
    fn into_response(self) -> Response {
        self.0.into_response()
    }
}

impl From<DomainError> for WopiError {
    fn from(error: DomainError) -> Self {
        let status = match &error {
            // The person lost the right to it, or it is closed.
            DomainError::EntityNotFound { .. } | DomainError::Forbidden { .. } => {
                StatusCode::NOT_FOUND
            }
            DomainError::Unavailable { .. } => StatusCode::SERVICE_UNAVAILABLE,
            DomainError::BusinessRule { rule_code, .. } if rule_code == "FILE_TOO_LARGE" => {
                StatusCode::PAYLOAD_TOO_LARGE
            }
            DomainError::Domain { .. }
            | DomainError::Validation { .. }
            | DomainError::BusinessRule { .. } => StatusCode::BAD_REQUEST,
            DomainError::Internal { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        };
        tracing::warn!(error = %error, status = status.as_u16(), "api.wopi.failed");
        Self(status)
    }
}

#[derive(Deserialize)]
struct TokenQuery {
    access_token: String,
}

/// A request that comes from the editor, for a window that is still signed in.
struct Window {
    caller: Caller,
    grant: EditGrant,
}

async fn authorize(
    state: &WopiState,
    id: Uuid,
    token: &str,
    uri: &OriginalUri,
    headers: &HeaderMap,
) -> Result<Window, WopiError> {
    // First, so that a stranger cannot make Inkspace ask the editor for its keys.
    let (caller, grant) = state
        .edits
        .authorize(token, id)
        .await?
        .ok_or(WopiError(StatusCode::UNAUTHORIZED))?;
    let proof = Proof {
        time_stamp: text(headers, "x-wopi-timestamp"),
        current: text(headers, "x-wopi-proof"),
        old: text(headers, "x-wopi-proofold"),
    };
    let path = uri.path_and_query().map_or("/", |path| path.as_str());
    if !state.editor.verify(&proof, token, path).await? {
        tracing::warn!(edit = %id, "api.wopi.proof.invalid");
        // The status the WOPI rules ask for.
        return Err(WopiError(StatusCode::INTERNAL_SERVER_ERROR));
    }
    Ok(Window { caller, grant })
}

fn text(headers: &HeaderMap, name: &str) -> String {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned()
}

/// `CheckFileInfo`.
#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
struct CheckFileInfo {
    base_file_name: String,
    size: u64,
    version: String,
    owner_id: String,
    user_id: String,
    user_friendly_name: String,
    /// Shown above the document.
    breadcrumb_folder_name: String,
    post_message_origin: String,
    user_can_write: bool,
    read_only: bool,
    supports_locks: bool,
    supports_get_lock: bool,
    supports_extended_lock_length: bool,
    supports_update: bool,
    /// "Save as" would make files without saying where.
    user_can_not_write_relative: bool,
}

async fn file_info(
    State(state): State<WopiState>,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<TokenQuery>,
    uri: OriginalUri,
    headers: HeaderMap,
) -> Result<Json<CheckFileInfo>, WopiError> {
    let window = authorize(&state, id, &query.access_token, &uri, &headers).await?;
    let info = state.edits.file_info(&window.caller, &window.grant).await?;
    let user_id = window.caller.user_id.simple().to_string();
    Ok(Json(CheckFileInfo {
        base_file_name: info.name,
        size: info.size,
        version: info.version.to_string(),
        owner_id: "inkspace".to_owned(),
        user_id,
        user_friendly_name: window.caller.name,
        breadcrumb_folder_name: info.source_name,
        post_message_origin: state.app_origin.to_string(),
        user_can_write: info.can_write,
        read_only: !info.can_write,
        supports_locks: true,
        supports_get_lock: true,
        supports_extended_lock_length: true,
        supports_update: true,
        user_can_not_write_relative: true,
    }))
}

/// `GetFile`.
async fn contents(
    State(state): State<WopiState>,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<TokenQuery>,
    uri: OriginalUri,
    headers: HeaderMap,
) -> Result<Response, WopiError> {
    let window = authorize(&state, id, &query.access_token, &uri, &headers).await?;
    let (size, content) = state.edits.contents(&window.caller, &window.grant).await?;
    let headers = [
        ("content-type", "application/octet-stream".to_owned()),
        ("content-length", size.to_string()),
    ];
    Ok((headers, Body::from_stream(content)).into_response())
}

/// `Lock`, `GetLock`, `RefreshLock`, `Unlock` and `UnlockAndRelock`.
async fn lock(
    State(state): State<WopiState>,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<TokenQuery>,
    uri: OriginalUri,
    headers: HeaderMap,
) -> Result<Response, WopiError> {
    let window = authorize(&state, id, &query.access_token, &uri, &headers).await?;
    let lock = text(&headers, LOCK);
    let old = text(&headers, "x-wopi-oldlock");
    let operation = text(&headers, "x-wopi-override");
    if operation != "GET_LOCK" && (lock.is_empty() || lock.len() > MAX_LOCK_LENGTH) {
        return Err(WopiError(StatusCode::BAD_REQUEST));
    }
    let request = match operation.as_str() {
        "GET_LOCK" => LockRequest::Get,
        "LOCK" if old.is_empty() => LockRequest::Lock(lock),
        "LOCK" => LockRequest::Relock { old, new: lock },
        "REFRESH_LOCK" => LockRequest::Refresh(lock),
        "UNLOCK" => LockRequest::Unlock(lock),
        _ => return Err(WopiError(StatusCode::NOT_IMPLEMENTED)),
    };
    let result = state
        .edits
        .lock(&window.caller, &window.grant, request)
        .await?;
    Ok(match result {
        LockResult::Done { lock, version } => {
            ([(LOCK, lock), (VERSION, version.to_string())]).into_response()
        }
        LockResult::Mismatch(held) => (StatusCode::CONFLICT, [(LOCK, held)]).into_response(),
    })
}

/// `PutFile`.
async fn put(
    State(state): State<WopiState>,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<TokenQuery>,
    uri: OriginalUri,
    headers: HeaderMap,
    body: Body,
) -> Result<Response, WopiError> {
    let window = authorize(&state, id, &query.access_token, &uri, &headers).await?;
    let lock = Some(text(&headers, LOCK)).filter(|lock| !lock.is_empty());
    let result = state
        .edits
        .put(
            &window.caller,
            &window.grant,
            lock.as_deref(),
            transfer::content(body),
        )
        .await?;
    Ok(match result {
        PutResult::Saved { version } => {
            ([(VERSION, version.to_string())], Json(json!({}))).into_response()
        }
        PutResult::Mismatch(held) => (StatusCode::CONFLICT, [(LOCK, held)]).into_response(),
        PutResult::Conflict(_) => (
            StatusCode::CONFLICT,
            Json(json!({ "COOLStatusCode": CHANGED_ELSEWHERE })),
        )
            .into_response(),
        PutResult::Waiting => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    })
}

#[cfg(test)]
mod tests {
    use axum::http::Method;
    use serde_json::{Value, json};

    use super::*;
    use crate::helpers::testing::{Server, TestResponse, request, send};

    /// An editor window with the document `team/plan.docx`.
    struct Editor {
        server: Server,
        id: String,
        opened: Value,
    }

    impl Editor {
        async fn open(source: &str) -> Self {
            let server = Server::start().await;
            server.write("team/plan.docx", "one");
            server.write("archive/plan.docx", "one");
            let place = json!({ "sourceId": source, "path": "plan.docx" }).to_string();
            let opened = server.owner(Method::POST, "/api/edits", place).await;
            assert_eq!(opened.status, StatusCode::OK, "{}", opened.text);
            let opened = opened.body["data"].clone();
            Self {
                id: opened["edit"]["id"].as_str().expect("an id").to_owned(),
                server,
                opened,
            }
        }

        async fn send(
            &self,
            method: Method,
            path: &str,
            headers: &[(&'static str, &str)],
            body: &'static str,
        ) -> TestResponse {
            let token = self.opened["accessToken"].as_str().expect("a token");
            self.send_as(token, method, path, headers, body).await
        }

        async fn send_as(
            &self,
            token: &str,
            method: Method,
            path: &str,
            headers: &[(&'static str, &str)],
            body: &'static str,
        ) -> TestResponse {
            let uri = format!("/wopi/files/{}{path}?access_token={token}", self.id);
            let mut request = request(method, &uri, None, body);
            for (name, value) in headers {
                request
                    .headers_mut()
                    .insert(*name, value.parse().expect("value"));
            }
            send(self.server.wopi.clone(), request).await
        }
    }

    #[tokio::test]
    async fn loads_locks_and_saves_a_document() {
        let editor = Editor::open("team").await;
        let url = editor.opened["editorUrl"].as_str().expect("a page");
        assert_eq!(
            url,
            format!(
                "https://office.example/word/edit?WOPISrc=http%3A%2F%2Fink%3A3001%2Fwopi%2Ffiles%2F{}",
                editor.id
            )
        );
        assert_eq!(editor.opened["access"], "edit");
        assert_eq!(editor.opened["notice"], "not_protected");

        let info = editor.send(Method::GET, "", &[], "").await;
        assert_eq!(info.status, StatusCode::OK, "{}", info.text);
        assert_eq!(info.body["BaseFileName"], "plan.docx");
        assert_eq!(info.body["Size"], 3);
        assert_eq!(info.body["UserCanWrite"], true);
        assert_eq!(info.body["PostMessageOrigin"], "https://ink.example");

        let lock = [("x-wopi-override", "LOCK"), (LOCK, "L")];
        let locked = editor.send(Method::POST, "", &lock, "").await;
        assert_eq!(locked.status, StatusCode::OK);
        let content = editor.send(Method::GET, "/contents", &[], "").await;
        assert_eq!(content.text, "one");

        let put = [("x-wopi-override", "PUT"), (LOCK, "L")];
        let saved = editor.send(Method::POST, "/contents", &put, "two").await;
        assert_eq!(saved.status, StatusCode::OK, "{}", saved.text);
        assert_ne!(saved.headers[VERSION], locked.headers[VERSION]);
        assert_eq!(editor.server.text("team/plan.docx"), "two");

        let other = [("x-wopi-override", "PUT"), (LOCK, "M")];
        let refused = editor.send(Method::POST, "/contents", &other, "bad").await;
        assert_eq!(refused.status, StatusCode::CONFLICT);
        assert_eq!(refused.headers[LOCK], "L");
        let unlock = [("x-wopi-override", "UNLOCK"), (LOCK, "L")];
        let unlocked = editor.send(Method::POST, "", &unlock, "").await;
        assert_eq!(unlocked.status, StatusCode::OK);
        let get = [("x-wopi-override", "GET_LOCK")];
        let held = editor.send(Method::POST, "", &get, "").await;
        assert_eq!(held.headers[LOCK], "");
    }

    #[tokio::test]
    async fn a_conflict_waits_for_the_person() {
        let editor = Editor::open("team").await;
        let lock = [("x-wopi-override", "LOCK"), (LOCK, "L")];
        editor.send(Method::POST, "", &lock, "").await;
        editor.send(Method::GET, "/contents", &[], "").await;
        editor.server.write("team/plan.docx", "theirs");
        let put = [("x-wopi-override", "PUT"), (LOCK, "L")];
        let conflict = editor.send(Method::POST, "/contents", &put, "ours").await;
        assert_eq!(conflict.status, StatusCode::CONFLICT);
        assert_eq!(conflict.body["COOLStatusCode"], 1010);
        assert_eq!(editor.server.text("team/plan.docx"), "theirs");

        let server = &editor.server;
        let waiting = server.owner(Method::GET, "/api/edits", "").await;
        assert_eq!(waiting.body["items"][0]["id"], editor.id);
        assert_eq!(waiting.body["items"][0]["unsaved"]["reason"], "changed");
        let uri = format!("/api/edits/{}/resolve", editor.id);
        let choice = json!({ "choice": "overwrite" }).to_string();
        let resolved = server.owner(Method::POST, &uri, choice).await;
        assert_eq!(resolved.status, StatusCode::OK, "{}", resolved.text);
        assert_eq!(resolved.body["data"].get("unsaved"), None);
        assert_eq!(server.text("team/plan.docx"), "ours");
    }

    #[tokio::test]
    async fn a_read_only_document_takes_no_changes() {
        let editor = Editor::open("archive").await;
        assert_eq!(editor.opened["access"], "view");
        assert_eq!(editor.opened["notice"], "no_permission");
        let info = editor.send(Method::GET, "", &[], "").await;
        assert_eq!(info.body["UserCanWrite"], false);
        assert_eq!(info.body["ReadOnly"], true);
        let put = [("x-wopi-override", "PUT"), (LOCK, "L")];
        let refused = editor.send(Method::POST, "/contents", &put, "two").await;
        assert_eq!(refused.status, StatusCode::NOT_FOUND);
        assert_eq!(editor.server.text("archive/plan.docx"), "one");
    }

    #[tokio::test]
    async fn refuses_strangers_unknown_operations_and_huge_files() {
        let editor = Editor::open("team").await;
        let stranger = editor.send_as("made-up", Method::GET, "", &[], "").await;
        assert_eq!(stranger.status, StatusCode::UNAUTHORIZED);
        for (name, status) in [
            ("PUT_RELATIVE", StatusCode::NOT_IMPLEMENTED),
            ("RENAME_FILE", StatusCode::NOT_IMPLEMENTED),
        ] {
            let headers = [("x-wopi-override", name), (LOCK, "L")];
            let refused = editor.send(Method::POST, "", &headers, "").await;
            assert_eq!(refused.status, status, "{name}");
        }
        let without = [("x-wopi-override", "LOCK")];
        let refused = editor.send(Method::POST, "", &without, "").await;
        assert_eq!(refused.status, StatusCode::BAD_REQUEST);

        let lock = [("x-wopi-override", "LOCK"), (LOCK, "L")];
        editor.send(Method::POST, "", &lock, "").await;
        editor.send(Method::GET, "/contents", &[], "").await;
        let huge: &'static str = "a".repeat(5 * 1024 * 1024).leak();
        let put = [("x-wopi-override", "PUT"), (LOCK, "L")];
        let refused = editor.send(Method::POST, "/contents", &put, huge).await;
        assert_eq!(refused.status, StatusCode::PAYLOAD_TOO_LARGE);
        assert_eq!(editor.server.text("team/plan.docx"), "one");
    }

    #[tokio::test]
    async fn people_and_the_editor_use_different_ports() {
        let editor = Editor::open("team").await;
        let uri = format!("/wopi/files/{}?access_token=a", editor.id);
        let on_app = send(
            editor.server.app.clone(),
            request(Method::GET, &uri, None, ""),
        )
        .await;
        assert_eq!(on_app.status, StatusCode::NOT_FOUND);
        let sources = request(Method::GET, "/api/sources", Some(&editor.server.owner), "");
        let on_wopi = send(editor.server.wopi.clone(), sources).await;
        assert_eq!(on_wopi.status, StatusCode::NOT_FOUND);
    }
}
