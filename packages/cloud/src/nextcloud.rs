use std::time::Duration;

use inkspace_core::{
    AppPassword, CloudServer, Credential, DocumentFilter, DocumentPath, DomainError, DomainResult,
    Entry, OAuthClient, RemoteAccount, StartedGrant, TokenGrant,
};
use percent_encoding::percent_decode_str;
use reqwest::header::{ACCEPT, CONTENT_TYPE};
use reqwest::{Client, RequestBuilder, StatusCode};
use serde::Deserialize;
use url::Url;

use crate::http::{ANSWER_TIME, json, refused, send, sign, unexpected};
use crate::source::{CloudSource, method};
use crate::webdav::{encode, escape, search_body};

pub const FILES: &str = "/remote.php/dav/files";
const POLL_INTERVAL: Duration = Duration::from_secs(3);

pub fn files_root(server: &CloudServer, account: &RemoteAccount) -> String {
    format!("{}{FILES}/{}", server.url, encode(&account.id))
}

/// The envelope of Nextcloud's own API.
#[derive(Deserialize)]
struct Ocs<T> {
    ocs: OcsData<T>,
}

#[derive(Deserialize)]
struct OcsData<T> {
    data: T,
}

fn ocs(request: RequestBuilder) -> RequestBuilder {
    request
        .header("OCS-APIRequest", "true")
        .header(ACCEPT, "application/json")
        .timeout(ANSWER_TIME)
}

#[derive(Deserialize)]
struct User {
    id: String,
    #[serde(rename = "displayname")]
    name: Option<String>,
}

pub async fn account(
    http: &Client,
    server: &CloudServer,
    credential: &Credential,
) -> DomainResult<RemoteAccount> {
    let request = ocs(http.get(format!("{}/ocs/v2.php/cloud/user", server.url)));
    let response = send(&server.name, sign(request, credential)).await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    let user: Ocs<User> = json(&server.name, response).await?;
    let user = user.ocs.data;
    Ok(RemoteAccount {
        name: user.name.unwrap_or_else(|| user.id.clone()),
        id: user.id,
    })
}

#[derive(Deserialize)]
struct Capabilities {
    capabilities: Apps,
}

#[derive(Deserialize)]
struct Apps {
    #[serde(default)]
    files: FilesApp,
}

#[derive(Default, Deserialize)]
struct FilesApp {
    /// The version of the app that enforces locks.
    locking: Option<String>,
}

pub async fn has_locks(source: &CloudSource) -> DomainResult<bool> {
    let server = &source.server;
    let address = format!("{}/ocs/v2.php/cloud/capabilities", server.url);
    let response = source.ask(|http| ocs(http.get(&address))).await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    let found: Ocs<Capabilities> = json(&server.name, response).await?;
    Ok(found.ocs.data.capabilities.files.locking.is_some())
}

#[derive(Deserialize)]
struct LoginFlow {
    poll: Poll,
    login: String,
}

#[derive(Deserialize)]
struct Poll {
    token: String,
}

#[derive(Deserialize)]
struct Login {
    #[serde(rename = "loginName")]
    username: String,
    #[serde(rename = "appPassword")]
    password: String,
}

/// Login Flow v2: the person signs in on their server, which makes an app password for Inkspace.
pub async fn start(http: &Client, server: &CloudServer) -> DomainResult<StartedGrant> {
    let request = http
        .post(format!("{}/index.php/login/v2", server.url))
        .timeout(ANSWER_TIME);
    let response = send(&server.name, request).await?;
    if response.status() != StatusCode::OK {
        return Err(refused(&server.name, response.status()));
    }
    let flow: LoginFlow = json(&server.name, response).await?;
    // The server builds this address from the one Inkspace asked, which the person may not reach.
    let page = flow
        .login
        .split_once("/login/v2/")
        .map(|(_, rest)| format!("{}/index.php/login/v2/{rest}", server.public_url))
        .ok_or_else(|| unexpected(&server.name, "no login page"))?;
    Ok(StartedGrant {
        url: page,
        user_code: None,
        interval: POLL_INTERVAL,
        secret: flow.poll.token,
    })
}

pub async fn poll(
    http: &Client,
    server: &CloudServer,
    secret: &str,
) -> DomainResult<Option<Credential>> {
    let request = http
        .post(format!("{}/index.php/login/v2/poll", server.url))
        .form(&[("token", secret)])
        .timeout(ANSWER_TIME);
    let response = send(&server.name, request).await?;
    match response.status() {
        StatusCode::OK => {
            let login: Login = json(&server.name, response).await?;
            Ok(Some(Credential::AppPassword(AppPassword {
                username: login.username,
                password: login.password,
            })))
        }
        StatusCode::NOT_FOUND => Ok(None),
        status => Err(refused(&server.name, status)),
    }
}

/// Removes the app password, or the session of an OAuth2 token, which is one too.
pub async fn revoke(
    http: &Client,
    server: &CloudServer,
    credential: &Credential,
) -> DomainResult<()> {
    let request = ocs(http.delete(format!("{}/ocs/v2.php/core/apppassword", server.url)));
    let response = send(&server.name, sign(request, credential)).await?;
    match response.status() {
        StatusCode::OK | StatusCode::UNAUTHORIZED => Ok(()),
        status => Err(refused(&server.name, status)),
    }
}

fn oauth(server: &CloudServer) -> DomainResult<&OAuthClient> {
    server.oauth.as_ref().ok_or_else(|| {
        DomainError::business_rule(
            format!("OAuth2 is not set up for '{}'.", server.name),
            "OAUTH_NOT_SET_UP",
        )
    })
}

pub fn authorize_url(server: &CloudServer, state: &str, callback: &str) -> DomainResult<String> {
    let client = oauth(server)?;
    let page = format!("{}/index.php/apps/oauth2/authorize", server.public_url);
    Url::parse_with_params(
        &page,
        [
            ("response_type", "code"),
            ("client_id", &client.client_id),
            ("redirect_uri", callback),
            ("state", state),
        ],
    )
    .map(String::from)
    .map_err(|error| DomainError::internal("cloud.authorize.address", error))
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: String,
}

/// Trades a code or a refresh token (`grant`) for a new pair of tokens.
pub async fn tokens(
    http: &Client,
    server: &CloudServer,
    grant: &[(&str, &str)],
) -> DomainResult<TokenGrant> {
    let client = oauth(server)?;
    let request = http
        .post(format!("{}/index.php/apps/oauth2/api/v1/token", server.url))
        .basic_auth(&client.client_id, Some(&client.client_secret))
        .form(grant)
        .timeout(ANSWER_TIME);
    let response = send(&server.name, request).await?;
    match response.status() {
        StatusCode::OK => {}
        // The code or token is spent or was withdrawn.
        StatusCode::BAD_REQUEST => {
            return Err(refused(&server.name, StatusCode::UNAUTHORIZED));
        }
        status => return Err(refused(&server.name, status)),
    }
    let tokens: Tokens = json(&server.name, response).await?;
    Ok(TokenGrant {
        access: tokens.access_token,
        refresh: tokens.refresh_token,
    })
}

pub async fn find(source: &CloudSource, filter: &DocumentFilter) -> DomainResult<Vec<Entry>> {
    let extensions: String = filter
        .kinds()
        .iter()
        .flat_map(|kind| kind.extensions())
        .map(|extension| like(&format!("%.{extension}")))
        .collect();
    let mut condition = format!("<d:or>{extensions}</d:or>");
    if let Some(name) = &filter.name {
        condition = format!("<d:and>{condition}{}</d:and>", like(&format!("%{name}%")));
    }
    let mut entries = search(source, &condition, filter.limit).await?;
    // `%` and `_` in a name are wildcards for the server.
    entries.retain(|entry| !entry.is_folder && filter.matches(entry.path.name()));
    Ok(entries)
}

fn like(pattern: &str) -> String {
    format!(
        "<d:like><d:prop><d:displayname/></d:prop><d:literal>{}</d:literal></d:like>",
        escape(pattern)
    )
}

async fn search(source: &CloudSource, condition: &str, limit: usize) -> DomainResult<Vec<Entry>> {
    let address = format!("{}/remote.php/dav/", source.server.url);
    let scope = format!("/files/{}", encode(&source.account.id));
    let body = search_body(&scope, condition, limit);
    let response = source
        .ask(|http| {
            http.request(method("SEARCH"), &address)
                .header(CONTENT_TYPE, "text/xml")
                .body(body.clone())
                .timeout(ANSWER_TIME)
        })
        .await?;
    let resources = source.multistatus(response).await?;
    Ok(resources
        .into_iter()
        .map(|resource| resource.entry)
        .collect())
}

/// Where a link of the web interface points to.
#[derive(Debug, Eq, PartialEq)]
enum Target {
    FileId(String),
    /// Below the files of the account with this id. `None` means whoever is signed in.
    Path(Option<String>, String),
    PublicShare,
}

pub async fn resolve(source: &CloudSource, link: &Url) -> DomainResult<Option<DocumentPath>> {
    match parse_link(link) {
        Some(Target::FileId(id)) => {
            let condition =
                format!("<d:eq><d:prop><oc:fileid/></d:prop><d:literal>{id}</d:literal></d:eq>");
            let found = search(source, &condition, 1).await?;
            Ok(found.into_iter().next().map(|entry| entry.path))
        }
        Some(Target::Path(account, path)) => {
            let is_own = account.is_none_or(|account| account == source.account.id);
            Ok(is_own
                .then(|| DocumentPath::parse(path.trim_matches('/')).ok())
                .flatten())
        }
        Some(Target::PublicShare) => Err(DomainError::business_rule(
            "Public share links are not supported. Use the link of a file in your account.",
            "PUBLIC_LINK",
        )),
        None => Ok(None),
    }
}

fn parse_link(link: &Url) -> Option<Target> {
    let path = percent_decode_str(link.path()).decode_utf8().ok()?;
    let path = path.strip_prefix("/index.php").unwrap_or(&path);
    if let Some(rest) = path.strip_prefix(&format!("{FILES}/")) {
        let (account, path) = rest.split_once('/')?;
        return Some(Target::Path(Some(account.to_owned()), path.to_owned()));
    }
    if let Some(path) = path.strip_prefix("/remote.php/webdav/") {
        return Some(Target::Path(None, path.to_owned()));
    }
    if path.starts_with("/s/") {
        return Some(Target::PublicShare);
    }
    let id = if let Some(id) = path.strip_prefix("/f/") {
        id.to_owned()
    } else {
        let rest = path.strip_prefix("/apps/files")?;
        // The address names the file, or the folder it is in and the file to open.
        let query = |name: &str| {
            link.query_pairs()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.into_owned())
                .filter(|value| is_id(value))
        };
        let last = rest.trim_end_matches('/').rsplit('/').next();
        query("openfile")
            .or_else(|| last.filter(|last| is_id(last)).map(str::to_owned))
            .or_else(|| query("fileid"))?
    };
    is_id(&id).then_some(Target::FileId(id))
}

fn is_id(text: &str) -> bool {
    !text.is_empty() && text.len() <= 20 && text.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(rest: &str) -> Option<Target> {
        parse_link(&Url::parse(&format!("http://link.invalid{rest}")).expect("address"))
    }

    #[test]
    fn understands_the_links_of_nextcloud() {
        let id = |id: &str| Some(Target::FileId(id.to_owned()));
        assert_eq!(parse("/f/12"), id("12"));
        assert_eq!(parse("/index.php/f/12"), id("12"));
        assert_eq!(
            parse("/apps/files/files/12?dir=/Work&openfile=true"),
            id("12")
        );
        assert_eq!(parse("/index.php/apps/files/files/12"), id("12"));
        assert_eq!(parse("/apps/files/?dir=/Work&openfile=12"), id("12"));
        assert_eq!(parse("/apps/files/?dir=/Work&fileid=12"), id("12"));
        assert_eq!(
            parse("/remote.php/dav/files/ann/a%20b/c.docx"),
            Some(Target::Path(
                Some("ann".to_owned()),
                "a b/c.docx".to_owned()
            ))
        );
        assert_eq!(
            parse("/remote.php/webdav/c.docx"),
            Some(Target::Path(None, "c.docx".to_owned()))
        );
        assert_eq!(parse("/s/AbCd"), Some(Target::PublicShare));
        for link in ["/", "/f/", "/f/1%3C2", "/apps/files/?dir=/", "/settings/12"] {
            assert_eq!(parse(link), None, "{link}");
        }
    }
}
