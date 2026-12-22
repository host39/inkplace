use std::time::Duration;

use inkspace_core::{
    CloudServer, Credential, DocumentFilter, DocumentPath, DomainError, DomainResult, Entry,
    RemoteAccount, StartedGrant, TokenGrant,
};
use jiff::Timestamp;
use percent_encoding::percent_decode_str;
use reqwest::{Client, StatusCode};
use serde::Deserialize;
use serde_json::json as object;
use url::Url;

use crate::http::{ANSWER_TIME, json, refused, send, sign};
use crate::source::{CloudSource, header};

/// The folder that holds every drive of the account.
pub const FILES: &str = "/webdav/@drive";
/// The most results the server gives at a time.
const PAGE: usize = 200;
/// How many pages to look through for documents of one kind.
const MAX_PAGES: usize = 5;

/// The drives of an account that it may change.
pub struct Drives(Vec<String>);

impl Drives {
    pub fn can_write(&self, path: &DocumentPath) -> bool {
        let drive = path.as_str().split('/').next().unwrap_or_default();
        self.0.iter().any(|name| name == drive)
    }
}

#[derive(Deserialize)]
struct Drive {
    name: String,
    caller_role: Option<String>,
}

pub async fn drives(source: &CloudSource) -> DomainResult<Drives> {
    let server = &source.server;
    let address = format!("{}/api/drives", server.url);
    let response = source
        .ask(|http| http.get(&address).timeout(ANSWER_TIME))
        .await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    let drives: Vec<Drive> = json(&server.name, response).await?;
    Ok(Drives(
        drives
            .into_iter()
            .filter(|drive| matches!(drive.caller_role.as_deref(), Some("owner" | "editor")))
            .map(|drive| drive.name)
            .collect(),
    ))
}

#[derive(Deserialize)]
struct Me {
    full: Profile,
}

#[derive(Deserialize)]
struct Profile {
    user: User,
}

#[derive(Deserialize)]
struct User {
    id: String,
    username: String,
}

pub async fn account(
    http: &Client,
    server: &CloudServer,
    credential: &Credential,
) -> DomainResult<RemoteAccount> {
    let request = http
        .get(format!("{}/api/auth/me", server.url))
        .timeout(ANSWER_TIME);
    let response = send(&server.name, sign(request, credential)).await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    let me: Me = json(&server.name, response).await?;
    let user = me.full.user;
    Ok(RemoteAccount {
        id: user.id,
        name: user.username,
    })
}

#[derive(Deserialize)]
struct DeviceGrant {
    device_code: String,
    user_code: String,
    verification_uri: String,
    verification_uri_complete: Option<String>,
    interval: Option<u64>,
}

/// The device grant (RFC 8628): the person agrees on their server, which then hands out tokens.
pub async fn start(http: &Client, server: &CloudServer) -> DomainResult<StartedGrant> {
    let request = http
        .post(format!("{}/api/auth/device/authorize", server.url))
        .json(&object!({ "client_name": "Inkspace", "scope": "oxicloud:files:rw" }))
        .timeout(ANSWER_TIME);
    let response = send(&server.name, request).await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    let grant: DeviceGrant = json(&server.name, response).await?;
    let page = grant
        .verification_uri_complete
        .unwrap_or(grant.verification_uri);
    Ok(StartedGrant {
        url: public(server, &page),
        user_code: Some(grant.user_code),
        interval: Duration::from_secs(grant.interval.unwrap_or(5)),
        secret: grant.device_code,
    })
}

/// The page under the address people use. The server knows only the one Inkspace asked.
fn public(server: &CloudServer, page: &str) -> String {
    match Url::parse(page) {
        Ok(page) => {
            let query = page
                .query()
                .map(|query| format!("?{query}"))
                .unwrap_or_default();
            format!("{}{}{query}", server.public_url, page.path())
        }
        Err(_) => server.public_url.clone(),
    }
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: String,
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Refusal {
    error: String,
}

pub async fn poll(
    http: &Client,
    server: &CloudServer,
    secret: &str,
) -> DomainResult<Option<Credential>> {
    let request = http
        .post(format!("{}/api/auth/device/token", server.url))
        .json(&object!({
            "device_code": secret,
            "grant_type": "urn:ietf:params:oauth:grant-type:device_code",
        }))
        .timeout(ANSWER_TIME);
    let response = send(&server.name, request).await?;
    match response.status() {
        StatusCode::OK => {
            let tokens: Tokens = json(&server.name, response).await?;
            Ok(Some(Credential::Tokens(TokenGrant {
                access: tokens.access_token,
                refresh: tokens.refresh_token,
            })))
        }
        StatusCode::BAD_REQUEST => {
            let refusal: Refusal = json(&server.name, response).await?;
            match refusal.error.as_str() {
                "authorization_pending" | "slow_down" => Ok(None),
                _ => Err(DomainError::business_rule(
                    format!(
                        "The sign-in on '{}' was refused or took too long.",
                        server.name
                    ),
                    "SIGN_IN_REFUSED",
                )),
            }
        }
        status => Err(refused(&server.name, status)),
    }
}

pub async fn refresh(
    http: &Client,
    server: &CloudServer,
    tokens: &TokenGrant,
) -> DomainResult<TokenGrant> {
    let request = http
        .post(format!("{}/api/auth/refresh", server.url))
        .json(&object!({ "refresh_token": tokens.refresh }))
        .timeout(ANSWER_TIME);
    let response = send(&server.name, request).await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    let tokens: Tokens = json(&server.name, response).await?;
    Ok(TokenGrant {
        access: tokens.access_token,
        refresh: tokens.refresh_token,
    })
}

/// Ends the session of a pair of tokens. An app password can only be deleted by a signed-in
/// person, so the web app tells them to do that.
pub async fn revoke(
    http: &Client,
    server: &CloudServer,
    credential: &Credential,
) -> DomainResult<()> {
    let Credential::Tokens(tokens) = credential else {
        return Ok(());
    };
    let request = http
        .post(format!("{}/api/auth/logout", server.url))
        .json(&object!({ "refresh_token": tokens.refresh }))
        .timeout(ANSWER_TIME);
    let response = send(&server.name, sign(request, credential)).await?;
    match response.status() {
        status if status.is_success() => Ok(()),
        StatusCode::UNAUTHORIZED => Ok(()),
        status => Err(refused(&server.name, status)),
    }
}

#[derive(Deserialize)]
struct Page {
    items: Vec<Item>,
    next_cursor: Option<String>,
}

#[derive(Deserialize)]
struct Item {
    resource_type: String,
    resource: Found,
}

#[derive(Deserialize)]
struct Found {
    id: String,
    path: String,
    #[serde(default)]
    size: u64,
    modified_at: Option<Timestamp>,
    #[serde(default)]
    etag: String,
}

impl Found {
    fn path(&self) -> Option<DocumentPath> {
        DocumentPath::parse(self.path.trim_start_matches('/')).ok()
    }
}

async fn search(source: &CloudSource, name: &str, cursor: Option<&str>) -> DomainResult<Page> {
    let server = &source.server;
    let address = format!("{}/api/search", server.url);
    let page = PAGE.to_string();
    let response = source
        .ask(|http| {
            http.get(&address)
                .query(&[
                    ("query", name),
                    ("type", "document"),
                    ("order_by", "modified_at"),
                    ("reverse", "true"),
                    ("limit", &page),
                ])
                .query(&cursor.map(|cursor| ("cursor", cursor)).as_slice())
                .timeout(ANSWER_TIME)
        })
        .await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    json(&server.name, response).await
}

pub async fn find(source: &CloudSource, filter: &DocumentFilter) -> DomainResult<Vec<Entry>> {
    let drives = source.drives().await?;
    let name = filter.name.as_deref().unwrap_or_default();
    let mut entries = Vec::new();
    let mut cursor = None;
    // The server also finds other types and text inside documents, so a page may hold few matches.
    for _ in 0..MAX_PAGES {
        let page = search(source, name, cursor.as_deref()).await?;
        for item in page.items {
            let Some(path) = item.resource.path() else {
                continue;
            };
            if item.resource_type == "file" && filter.matches(path.name()) {
                entries.push(Entry {
                    can_write: drives.can_write(&path),
                    path,
                    is_folder: false,
                    size: item.resource.size,
                    modified: item.resource.modified_at.map(Into::into),
                    revision: item.resource.etag,
                    is_external: false,
                });
            }
        }
        cursor = page.next_cursor;
        if cursor.is_none() || entries.len() >= filter.limit {
            break;
        }
    }
    entries.truncate(filter.limit);
    Ok(entries)
}

/// Where a link of the web interface points to.
#[derive(Debug, Eq, PartialEq)]
enum Target {
    FileId(String),
    Path(String),
}

pub async fn resolve(source: &CloudSource, link: &Url) -> DomainResult<Option<DocumentPath>> {
    match parse_link(link) {
        Some(Target::FileId(id)) => find_id(source, &id).await,
        Some(Target::Path(path)) => Ok(DocumentPath::parse(path.trim_matches('/')).ok()),
        None => Ok(None),
    }
}

/// The server tells the name of a file by its id, and the path only in a search.
async fn find_id(source: &CloudSource, id: &str) -> DomainResult<Option<DocumentPath>> {
    let address = format!("{}/api/files/{id}", source.server.url);
    let response = source
        .ask(|http| http.head(&address).timeout(ANSWER_TIME))
        .await?;
    match response.status() {
        StatusCode::OK => {}
        StatusCode::NOT_FOUND | StatusCode::FORBIDDEN => return Ok(None),
        status => return Err(refused(&source.server.name, status)),
    }
    let Some(name) = header(&response, "content-disposition")
        .as_deref()
        .and_then(file_name)
    else {
        return Ok(None);
    };
    let mut cursor = None;
    for _ in 0..MAX_PAGES {
        let page = search(source, &name, cursor.as_deref()).await?;
        if let Some(item) = page.items.iter().find(|item| item.resource.id == id) {
            return Ok(item.resource.path());
        }
        cursor = page.next_cursor;
        if cursor.is_none() {
            break;
        }
    }
    Ok(None)
}

/// The name in `attachment; filename="..."; filename*=UTF-8''...`.
fn file_name(disposition: &str) -> Option<String> {
    let (_, name) = disposition.split_once("filename*=UTF-8''")?;
    let name = name.split(';').next()?;
    Some(percent_decode_str(name).decode_utf8().ok()?.into_owned())
}

fn parse_link(link: &Url) -> Option<Target> {
    let path = percent_decode_str(link.path()).decode_utf8().ok()?;
    if let Some(path) = path.strip_prefix(&format!("{FILES}/")) {
        return Some(Target::Path(path.to_owned()));
    }
    let last = path.strip_prefix("/files/")?;
    let file = link
        .query_pairs()
        .find(|(key, _)| key == "file")
        .map(|(_, value)| value.into_owned());
    let id = file.unwrap_or_else(|| last.trim_end_matches('/').to_owned());
    is_id(&id).then_some(Target::FileId(id))
}

fn is_id(text: &str) -> bool {
    text.len() == 36
        && text
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit() || byte == b'-')
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "fb5d045e-621a-4f76-8f5e-af05b8de6764";

    #[test]
    fn understands_the_links_of_oxicloud() {
        let parse = |rest: &str| {
            parse_link(&Url::parse(&format!("http://link.invalid{rest}")).expect("address"))
        };
        let id = Some(Target::FileId(ID.to_owned()));
        assert_eq!(parse(&format!("/files/{ID}")), id);
        assert_eq!(
            parse(&format!(
                "/files/20bda00c-0228-4666-b385-ecc3584b75c0?file={ID}"
            )),
            id
        );
        assert_eq!(
            parse("/webdav/@drive/Personal/a%20b.docx"),
            Some(Target::Path("Personal/a b.docx".to_owned()))
        );
        for link in ["/", "/files/", "/files/..%2f..", "/settings"] {
            assert_eq!(parse(link), None, "{link}");
        }
    }

    #[test]
    fn reads_the_name_of_a_download() {
        assert_eq!(
            file_name("attachment; filename=\"a.docx\"; filename*=UTF-8''%C3%BC%20a.docx")
                .as_deref(),
            Some("ü a.docx")
        );
        assert_eq!(file_name("attachment"), None);
    }
}
