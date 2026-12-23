//! The connectors against recorded answers of Nextcloud and OxiCloud.

use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use futures_util::StreamExt;
use inkspace_cloud::Cloud;
use inkspace_core::{
    AppPassword, ByteStream, CloudGateway, CloudServer, Credential, CredentialSource,
    DocumentFilter, DocumentPath, DomainResult, Locking, OAuthClient, RemoteAccount, Replace,
    ServerKind, Source, SourceId, SourceInfo, TokenGrant,
};
use serde_json::json;
use uuid::Uuid;
use wiremock::matchers::{
    any, basic_auth, bearer_token, body_string_contains, header, method, path, query_param,
};
use wiremock::{Mock, MockServer, ResponseTemplate};

const CALLBACK: &str = "https://ink.example/connections/callback";
const PLAN: &str = "/remote.php/dav/files/ann/plan.docx";

/// A credential that can be renewed once.
struct Credentials(Mutex<(Credential, Option<Credential>)>);

#[async_trait]
impl CredentialSource for Credentials {
    async fn current(&self) -> DomainResult<Credential> {
        Ok(self.0.lock().expect("lock").0.clone())
    }

    async fn renew(&self, _rejected: &Credential) -> DomainResult<Option<Credential>> {
        let mut credentials = self.0.lock().expect("lock");
        let next = credentials.1.take();
        if let Some(next) = &next {
            credentials.0 = next.clone();
        }
        Ok(next)
    }
}

fn password() -> Credential {
    Credential::AppPassword(AppPassword {
        username: "ann".to_owned(),
        password: "app-password".to_owned(),
    })
}

fn tokens(name: &str) -> Credential {
    Credential::Tokens(TokenGrant {
        access: name.to_owned(),
        refresh: format!("{name}-refresh"),
    })
}

fn server(kind: ServerKind, url: &str) -> CloudServer {
    CloudServer {
        id: "cloud".to_owned(),
        name: "Cloud".to_owned(),
        kind,
        url: url.to_owned(),
        public_url: "https://cloud.example/sub".to_owned(),
        oauth: Some(OAuthClient {
            client_id: "ink".to_owned(),
            client_secret: "secret".to_owned(),
        }),
    }
}

fn gateway(server: &CloudServer) -> Cloud {
    Cloud::new([(server, None)], CALLBACK.to_owned()).expect("clients")
}

fn source_with(
    server: &CloudServer,
    credential: Credential,
    renewed: Option<Credential>,
) -> Arc<dyn Source> {
    let info = SourceInfo {
        id: SourceId::connection(Uuid::new_v4()),
        name: "Cloud".to_owned(),
        kind: server.kind.into(),
        account: None,
        address: None,
        is_writable: true,
    };
    let account = RemoteAccount {
        id: "ann".to_owned(),
        name: "Ann".to_owned(),
    };
    let credentials = Arc::new(Credentials(Mutex::new((credential, renewed))));
    gateway(server).source(server, info, &account, credentials)
}

fn nextcloud(mock: &MockServer) -> Arc<dyn Source> {
    source_with(
        &server(ServerKind::Nextcloud, &mock.uri()),
        password(),
        None,
    )
}

fn at(text: &str) -> DocumentPath {
    DocumentPath::parse(text).expect("path")
}

fn content(text: &'static str) -> ByteStream {
    Box::pin(futures_util::stream::iter([Ok(text.into())]))
}

/// The answer to PROPFIND and SEARCH for one file.
fn file(href: &str, permissions: &str, owner: &str) -> ResponseTemplate {
    let body = format!(
        r#"<?xml version="1.0"?><d:multistatus xmlns:d="DAV:" xmlns:oc="http://owncloud.org/ns"
        xmlns:nc="http://nextcloud.org/ns"><d:response><d:href>{href}</d:href><d:propstat><d:prop>
        <d:resourcetype/><d:getetag>"e1"</d:getetag><d:getcontentlength>3</d:getcontentlength>
        <oc:permissions>{permissions}</oc:permissions>
        <nc:lock-owner-displayname>{owner}</nc:lock-owner-displayname></d:prop>
        <d:status>HTTP/1.1 200 OK</d:status></d:propstat></d:response></d:multistatus>"#
    );
    ResponseTemplate::new(207).set_body_string(body)
}

async fn on(mock: &MockServer, verb: &str, route: &str, answer: ResponseTemplate) {
    Mock::given(method(verb))
        .and(path(route))
        .respond_with(answer)
        .mount(mock)
        .await;
}

/// Folder and file, both there.
async fn with_plan(mock: &MockServer) {
    let folder = "/remote.php/dav/files/ann/";
    on(mock, "PROPFIND", folder, file(folder, "RGDNVCK", "")).await;
    on(mock, "PROPFIND", PLAN, file(PLAN, "RGDNVW", "Bo")).await;
}

#[tokio::test]
async fn a_server_that_is_down_is_reported_as_such() {
    let mock = MockServer::start().await;
    on(&mock, "PROPFIND", PLAN, ResponseTemplate::new(502)).await;
    let proxied = nextcloud(&mock).stat(&at("plan.docx")).await;
    assert_eq!(proxied.expect_err("down").code(), "SOURCE_UNAVAILABLE");

    let nobody = server(ServerKind::Nextcloud, "http://127.0.0.1:1");
    let source = source_with(&nobody, password(), None);
    let error = source.find(&DocumentFilter::default()).await;
    assert_eq!(error.expect_err("down").code(), "SOURCE_UNAVAILABLE");
    let error = gateway(&nobody).account(&nobody, &password()).await;
    assert_eq!(error.expect_err("down").code(), "SOURCE_UNAVAILABLE");
}

#[tokio::test]
async fn a_view_only_file_cannot_be_changed() {
    let mock = MockServer::start().await;
    on(&mock, "PROPFIND", PLAN, file(PLAN, "SRG", "")).await;
    let entry = nextcloud(&mock)
        .stat(&at("plan.docx"))
        .await
        .expect("found");
    assert!(!entry.can_write);
    assert_eq!((entry.size, entry.revision.as_str()), (3, "\"e1\""));
}

#[tokio::test]
async fn a_rejected_token_is_renewed_once() {
    let mock = MockServer::start().await;
    Mock::given(method("PROPFIND"))
        .and(bearer_token("new"))
        .respond_with(file(PLAN, "RGDNVW", ""))
        .expect(1)
        .mount(&mock)
        .await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(401))
        .mount(&mock)
        .await;
    let server = server(ServerKind::Nextcloud, &mock.uri());
    let source = source_with(&server, tokens("old"), Some(tokens("new")));
    source.stat(&at("plan.docx")).await.expect("renewed");

    for renewed in [None, Some(tokens("also-old"))] {
        let source = source_with(&server, tokens("old"), renewed);
        let error = source.stat(&at("plan.docx")).await.expect_err("expired");
        assert_eq!(error.code(), "SOURCE_SIGN_IN_EXPIRED");
    }
}

#[tokio::test]
async fn a_save_names_the_revision_and_the_lock() {
    let mock = MockServer::start().await;
    with_plan(&mock).await;
    Mock::given(method("PUT"))
        .and(path(PLAN))
        .and(basic_auth("ann", "app-password"))
        .and(header("If-Match", "\"e1\""))
        .and(header("If", "(<opaquelocktoken:1>)"))
        .and(header("Content-Length", "3"))
        .and(body_string_contains("two"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&mock)
        .await;
    nextcloud(&mock)
        .write(
            &at("plan.docx"),
            content("two"),
            3,
            Replace::Revision("\"e1\"".to_owned()),
            Some("opaquelocktoken:1"),
        )
        .await
        .expect("saved");
}

#[tokio::test]
async fn says_why_a_save_was_refused() {
    let revision = || Replace::Revision("\"e0\"".to_owned());
    for (status, replace, code) in [
        (412, revision(), "ENTRY_CHANGED"),
        (412, Replace::Never, "ENTRY_EXISTS"),
        (423, revision(), "ENTRY_LOCKED"),
        (404, revision(), "ENTITY_NOT_FOUND"),
        (403, revision(), "FORBIDDEN"),
        (507, revision(), "STORAGE_FULL"),
        (503, revision(), "SOURCE_UNAVAILABLE"),
    ] {
        let mock = MockServer::start().await;
        with_plan(&mock).await;
        on(&mock, "PUT", PLAN, ResponseTemplate::new(status)).await;
        let error = nextcloud(&mock)
            .write(&at("plan.docx"), content("two"), 3, replace, None)
            .await
            .expect_err("refused");
        assert_eq!(error.code(), code, "{status}");
    }
}

async fn with_capabilities(mock: &MockServer, files: serde_json::Value) {
    let body = json!({ "ocs": { "data": { "capabilities": { "files": files } } } });
    let answer = ResponseTemplate::new(200).set_body_json(body);
    on(mock, "GET", "/ocs/v2.php/cloud/capabilities", answer).await;
}

#[tokio::test]
async fn locks_only_where_a_lock_keeps_others_out() {
    let mock = MockServer::start().await;
    with_capabilities(&mock, json!({ "bigfilechunking": true })).await;
    let locking = nextcloud(&mock).lock(&at("plan.docx")).await;
    assert_eq!(locking.expect("answered"), Locking::Unsupported);
}

#[tokio::test]
async fn takes_refreshes_and_releases_a_lock() {
    let mock = MockServer::start().await;
    with_capabilities(&mock, json!({ "locking": "1.0" })).await;
    Mock::given(method("LOCK"))
        .and(path(PLAN))
        .and(header("If", "(<opaquelocktoken:1>)"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&mock)
        .await;
    Mock::given(method("LOCK"))
        .and(path(PLAN))
        .and(header("Timeout", "Second-1800"))
        .respond_with(ResponseTemplate::new(200).insert_header("Lock-Token", "<opaquelocktoken:1>"))
        .expect(1)
        .mount(&mock)
        .await;
    Mock::given(method("UNLOCK"))
        .and(path(PLAN))
        .and(header("Lock-Token", "<opaquelocktoken:1>"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&mock)
        .await;
    let source = nextcloud(&mock);
    let plan = at("plan.docx");
    let Locking::Locked(token) = source.lock(&plan).await.expect("answered") else {
        panic!("a lock");
    };
    source.refresh_lock(&plan, &token).await.expect("refreshed");
    source.unlock(&plan, &token).await.expect("released");
}

#[tokio::test]
async fn names_the_person_who_holds_the_lock() {
    let mock = MockServer::start().await;
    with_plan(&mock).await;
    with_capabilities(&mock, json!({ "locking": "1.0" })).await;
    on(&mock, "LOCK", PLAN, ResponseTemplate::new(423)).await;
    let locking = nextcloud(&mock).lock(&at("plan.docx")).await;
    assert_eq!(
        locking.expect("answered"),
        Locking::HeldByOther(Some("Bo".to_owned()))
    );
    let refresh = nextcloud(&mock).refresh_lock(&at("plan.docx"), "old").await;
    assert_eq!(refresh.expect_err("gone").code(), "ENTRY_LOCKED");
}

#[tokio::test]
async fn searches_and_follows_links() {
    let mock = MockServer::start().await;
    Mock::given(method("SEARCH"))
        .and(path("/remote.php/dav/"))
        .and(body_string_contains("<d:literal>42</d:literal>"))
        .respond_with(file(PLAN, "RGDNVW", ""))
        .mount(&mock)
        .await;
    Mock::given(method("SEARCH"))
        .and(body_string_contains("%a &amp; b%"))
        .respond_with(file("/remote.php/dav/files/ann/a%20%26%20b.docx", "G", ""))
        .mount(&mock)
        .await;
    let source = nextcloud(&mock);
    for link in [
        "https://cloud.example/sub/f/42",
        "https://cloud.example/sub/index.php/apps/files/files/42?dir=/&openfile=true",
        "https://cloud.example/sub/apps/files/?dir=/&openfile=42",
    ] {
        let found = source.resolve(link).await.expect("answered");
        assert_eq!(found, Some(at("plan.docx")), "{link}");
    }
    let elsewhere = source.resolve("https://other.example/f/42").await;
    assert_eq!(elsewhere.expect("answered"), None);
    let public = source.resolve("https://cloud.example/sub/s/AbC").await;
    assert_eq!(public.expect_err("refused").code(), "PUBLIC_LINK");

    let filter = DocumentFilter {
        name: Some("a & b".to_owned()),
        limit: 5,
        ..DocumentFilter::default()
    };
    let found = source.find(&filter).await.expect("found");
    assert_eq!(found[0].path, at("a & b.docx"));
}

#[tokio::test]
async fn signs_in_through_the_browser() {
    let mock = MockServer::start().await;
    let flow = json!({
        "poll": { "token": "poll-me", "endpoint": "http://evil.example/poll" },
        "login": "http://inner/index.php/login/v2/flow/abc",
    });
    let answer = ResponseTemplate::new(200).set_body_json(flow);
    on(&mock, "POST", "/index.php/login/v2", answer).await;
    let poll = "/index.php/login/v2/poll";
    Mock::given(path(poll))
        .and(body_string_contains("token=poll-me"))
        .respond_with(ResponseTemplate::new(404))
        .up_to_n_times(1)
        .mount(&mock)
        .await;
    let login = json!({ "server": "x", "loginName": "ann", "appPassword": "app-password" });
    let answer = ResponseTemplate::new(200).set_body_json(login);
    on(&mock, "POST", poll, answer).await;

    let server = server(ServerKind::Nextcloud, &mock.uri());
    let gateway = gateway(&server);
    let started = gateway.start(&server).await.expect("started");
    assert_eq!(
        started.url,
        "https://cloud.example/sub/index.php/login/v2/flow/abc"
    );
    let mut answers = Vec::new();
    for _ in 0..2 {
        answers.push(gateway.poll(&server, &started.secret).await.expect("asked"));
    }
    assert_eq!(answers, [None, Some(password())]);
}

#[tokio::test]
async fn signs_in_with_oauth() {
    let mock = MockServer::start().await;
    let token = "/index.php/apps/oauth2/api/v1/token";
    let pair = |name: &str| {
        let refresh = format!("{name}-refresh");
        let body = json!({ "access_token": name, "refresh_token": refresh, "user_id": "ann" });
        ResponseTemplate::new(200).set_body_json(body)
    };
    for (grant, name) in [("code=abc", "one"), ("refresh_token=one-refresh", "two")] {
        Mock::given(path(token))
            .and(basic_auth("ink", "secret"))
            .and(body_string_contains(grant))
            .respond_with(pair(name))
            .mount(&mock)
            .await;
    }
    on(&mock, "POST", token, ResponseTemplate::new(400)).await;

    let server = server(ServerKind::Nextcloud, &mock.uri());
    let gateway = gateway(&server);
    let page = gateway.authorize_url(&server, "the state").expect("page");
    assert_eq!(
        page,
        "https://cloud.example/sub/index.php/apps/oauth2/authorize?response_type=code\
         &client_id=ink&redirect_uri=https%3A%2F%2Fink.example%2Fconnections%2Fcallback\
         &state=the+state"
    );
    let first = gateway.exchange(&server, "abc").await.expect("tokens");
    assert_eq!(first, tokens("one"));
    let Credential::Tokens(first) = first else {
        panic!("tokens");
    };
    let second = gateway.refresh(&server, &first).await.expect("tokens");
    assert_eq!(Credential::Tokens(second.clone()), tokens("two"));
    let error = gateway.refresh(&server, &second).await;
    assert_eq!(error.expect_err("spent").code(), "SOURCE_SIGN_IN_EXPIRED");
}

#[tokio::test]
async fn asks_whose_a_credential_is() {
    let mock = MockServer::start().await;
    let nextcloud = json!({ "ocs": { "meta": { "status": "ok" }, "data": {
        "id": "ann", "displayname": "Ann Lee", "display-name": "Ann Lee", "email": null,
    } } });
    let oxicloud = json!({ "full": { "user": { "id": "7", "username": "Ann Lee" }, "active": true },
        "ui_preferences": {} });
    for (kind, route, body, id) in [
        (
            ServerKind::Nextcloud,
            "/ocs/v2.php/cloud/user",
            nextcloud,
            "ann",
        ),
        (ServerKind::OxiCloud, "/api/auth/me", oxicloud, "7"),
    ] {
        let answer = ResponseTemplate::new(200).set_body_json(body);
        on(&mock, "GET", route, answer).await;
        let server = server(kind, &mock.uri());
        let account = gateway(&server).account(&server, &password()).await;
        let account = account.expect("an account");
        assert_eq!(
            (account.id.as_str(), account.name.as_str()),
            (id, "Ann Lee")
        );
    }
}

#[tokio::test]
async fn removes_the_app_password_from_the_server() {
    let mock = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/ocs/v2.php/core/apppassword"))
        .and(basic_auth("ann", "app-password"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&mock)
        .await;
    let server = server(ServerKind::Nextcloud, &mock.uri());
    let revoked = gateway(&server).revoke(&server, &password()).await;
    revoked.expect("revoked");
}

#[tokio::test]
async fn oxicloud_says_who_may_write() {
    let mock = MockServer::start().await;
    let drives = json!([
        { "name": "Personal", "caller_role": "owner" },
        { "name": "Team", "caller_role": "viewer" },
    ]);
    let answer = ResponseTemplate::new(200).set_body_json(drives);
    on(&mock, "GET", "/api/drives", answer).await;
    let source = source_with(
        &server(ServerKind::OxiCloud, &mock.uri()),
        tokens("t"),
        None,
    );
    for (drive, can_write) in [("Personal", true), ("Team", false)] {
        let route = format!("/webdav/@drive/{drive}/a.docx");
        on(&mock, "PROPFIND", &route, file(&route, "", "")).await;
        let entry = source.stat(&at(&format!("{drive}/a.docx"))).await;
        assert_eq!(entry.expect("found").can_write, can_write, "{drive}");
    }

    let item = |kind: &str, path: &str| json!({ "resource_type": kind, "resource": { "id": "1", "path": path, "size": 1 } });
    let page = |items: Vec<serde_json::Value>, next: Option<&str>| {
        ResponseTemplate::new(200).set_body_json(json!({ "items": items, "next_cursor": next }))
    };
    let second = page(vec![item("file", "/Team/b.docx")], None);
    Mock::given(path("/api/search"))
        .and(query_param("cursor", "next"))
        .respond_with(second)
        .mount(&mock)
        .await;
    let folder = item("folder", "/Personal/c.docx");
    let first = page(vec![item("file", "/Personal/a.docx"), folder], Some("next"));
    on(&mock, "GET", "/api/search", first).await;
    let filter = DocumentFilter {
        limit: 10,
        ..DocumentFilter::default()
    };
    let found = source.find(&filter).await.expect("found");
    let found: Vec<_> = found
        .iter()
        .map(|entry| (entry.path.as_str(), entry.can_write))
        .collect();
    assert_eq!(found, [("Personal/a.docx", true), ("Team/b.docx", false)]);
}

#[tokio::test]
async fn reads_the_revision_of_the_bytes_it_got() {
    let mock = MockServer::start().await;
    with_plan(&mock).await;
    let answer = ResponseTemplate::new(200)
        .insert_header("ETag", "\"e2\"")
        .set_body_string("later");
    on(&mock, "GET", PLAN, answer).await;
    let mut file = nextcloud(&mock).read(&at("plan.docx")).await.expect("open");
    assert_eq!(
        (file.entry.size, file.entry.revision.as_str()),
        (5, "\"e2\"")
    );
    let chunk = file.content.next().await.expect("a chunk").expect("bytes");
    assert_eq!(&chunk[..], b"later");
}

#[tokio::test]
async fn a_save_reports_the_revision_it_made() {
    let mock = MockServer::start().await;
    // Somebody else saves right after Inkspace, so the server already names their revision.
    with_plan(&mock).await;
    let answer = ResponseTemplate::new(204).insert_header("ETag", "\"mine\"");
    on(&mock, "PUT", PLAN, answer).await;
    let revision = Replace::Revision("\"e0\"".to_owned());
    let saved = nextcloud(&mock)
        .write(&at("plan.docx"), content("two"), 3, revision, None)
        .await
        .expect("saved");
    assert_eq!(saved.revision, "\"mine\"");
}

#[tokio::test]
async fn never_replaces_a_file_without_a_revision() {
    let mock = MockServer::start().await;
    with_plan(&mock).await;
    Mock::given(method("PUT"))
        .respond_with(ResponseTemplate::new(204))
        .expect(0)
        .mount(&mock)
        .await;
    // Nextcloud takes an empty `If-Match` for none at all.
    let revision = Replace::Revision(String::new());
    let error = nextcloud(&mock)
        .write(&at("plan.docx"), content("two"), 3, revision, None)
        .await
        .expect_err("refused");
    assert_eq!(error.code(), "ENTRY_CHANGED");
}
