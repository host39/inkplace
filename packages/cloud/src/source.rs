use std::io;
use std::sync::Arc;

use async_trait::async_trait;
use futures_util::TryStreamExt;
use inkspace_core::{
    ByteStream, CloudServer, CredentialSource, DocumentFilter, DocumentPath, DomainError,
    DomainResult, Entry, Locking, OpenFile, RemoteAccount, Replace, ServerKind, Source, SourceInfo,
    error,
};
use reqwest::header::{CONTENT_LENGTH, CONTENT_TYPE, IF_MATCH, IF_NONE_MATCH};
use reqwest::{Body, Client, Method, RequestBuilder, Response, StatusCode};
use tokio::sync::OnceCell;

use crate::http::{ANSWER_TIME, refused, send, sign, text, unexpected};
use crate::nextcloud;
use crate::oxicloud::{self, Drives};
use crate::webdav::{LOCK_BODY, Resource, encode_path, parse_multistatus, propfind_body};

/// Asked of both servers. They drop a lock that is not refreshed for this long.
const LOCK_TIMEOUT: &str = "Second-1800";

/// The files of one account.
pub struct CloudSource {
    pub server: CloudServer,
    pub info: SourceInfo,
    pub account: RemoteAccount,
    pub http: Client,
    pub credentials: Arc<dyn CredentialSource>,
    /// Asked at most once per request.
    pub drives: OnceCell<Drives>,
    pub has_locks: OnceCell<bool>,
}

impl CloudSource {
    /// Where the files are on the server, without a trailing `/`.
    fn files(&self) -> String {
        match self.server.kind {
            ServerKind::Nextcloud => nextcloud::files_root(&self.server, &self.account),
            ServerKind::OxiCloud => format!("{}{}", self.server.url, oxicloud::FILES),
        }
    }

    /// The part of every address in an answer before the path of the file.
    fn marker(&self) -> String {
        match self.server.kind {
            ServerKind::Nextcloud => format!("{}/{}/", nextcloud::FILES, self.account.id),
            ServerKind::OxiCloud => format!("{}/", oxicloud::FILES),
        }
    }

    fn address(&self, path: &DocumentPath) -> String {
        format!("{}/{}", self.files(), encode_path(path))
    }

    /// Sends the request `build` makes, and once more when the credential could be renewed.
    pub async fn ask(&self, build: impl Fn(&Client) -> RequestBuilder) -> DomainResult<Response> {
        let mut credential = self.credentials.current().await?;
        let mut may_renew = true;
        loop {
            let request = sign(build(&self.http), &credential);
            let response = send(&self.server.name, request).await?;
            if response.status() != StatusCode::UNAUTHORIZED {
                return Ok(response);
            }
            let renewed = if may_renew {
                self.credentials.renew(&credential).await?
            } else {
                None
            };
            credential = renewed.ok_or_else(|| error::sign_in_expired(&self.server.name))?;
            may_renew = false;
        }
    }

    pub async fn multistatus(&self, response: Response) -> DomainResult<Vec<Resource>> {
        if response.status() != StatusCode::MULTI_STATUS {
            return Err(refused(&self.server.name, response.status()));
        }
        let text = text(&self.server.name, response).await?;
        parse_multistatus(&text, &self.marker())
            .ok_or_else(|| unexpected(&self.server.name, "not a multistatus"))
    }

    async fn propfind(&self, path: &DocumentPath, depth: &str) -> DomainResult<Vec<Resource>> {
        let address = self.address(path);
        let response = self
            .ask(|http| {
                http.request(method("PROPFIND"), &address)
                    .header("Depth", depth)
                    .header(CONTENT_TYPE, "application/xml")
                    .body(propfind_body())
                    .timeout(ANSWER_TIME)
            })
            .await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Err(error::missing(path));
        }
        let mut resources = self.multistatus(response).await?;
        if self.server.kind == ServerKind::OxiCloud {
            let drives = self.drives().await?;
            for resource in &mut resources {
                resource.entry.can_write = drives.can_write(&resource.entry.path);
            }
        }
        Ok(resources)
    }

    async fn resource(&self, path: &DocumentPath) -> DomainResult<Resource> {
        let resources = self.propfind(path, "0").await?;
        resources
            .into_iter()
            .find(|resource| resource.entry.path == *path)
            .ok_or_else(|| error::missing(path))
    }

    pub async fn drives(&self) -> DomainResult<&Drives> {
        self.drives.get_or_try_init(|| oxicloud::drives(self)).await
    }

    /// Whether a lock keeps others out. Nextcloud also answers without that, for Windows.
    async fn has_locks(&self) -> DomainResult<bool> {
        match self.server.kind {
            ServerKind::OxiCloud => Ok(true),
            ServerKind::Nextcloud => self
                .has_locks
                .get_or_try_init(|| nextcloud::has_locks(self))
                .await
                .copied(),
        }
    }
}

#[async_trait]
impl Source for CloudSource {
    fn info(&self) -> &SourceInfo {
        &self.info
    }

    async fn stat(&self, path: &DocumentPath) -> DomainResult<Entry> {
        Ok(self.resource(path).await?.entry)
    }

    async fn list(&self, folder: &DocumentPath) -> DomainResult<Vec<Entry>> {
        let resources = self.propfind(folder, "1").await?;
        Ok(resources
            .into_iter()
            .map(|resource| resource.entry)
            .filter(|entry| entry.path != *folder)
            .collect())
    }

    async fn find(&self, filter: &DocumentFilter) -> DomainResult<Vec<Entry>> {
        match self.server.kind {
            ServerKind::Nextcloud => nextcloud::find(self, filter).await,
            ServerKind::OxiCloud => oxicloud::find(self, filter).await,
        }
    }

    async fn read(&self, path: &DocumentPath) -> DomainResult<OpenFile> {
        let mut entry = self.stat(path).await?;
        let address = self.address(path);
        let response = self.ask(|http| http.get(&address)).await?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::NOT_FOUND => return Err(error::missing(path)),
            status => return Err(refused(&self.server.name, status)),
        }
        // The file may have changed since `stat`. What counts is the revision of these bytes.
        if let Some(revision) = header(&response, "etag") {
            entry.revision = revision;
        }
        if let Some(size) = response.content_length() {
            entry.size = size;
        }
        Ok(OpenFile {
            entry,
            content: Box::pin(
                response
                    .bytes_stream()
                    .map_err(|error| io::Error::other(error.without_url())),
            ),
        })
    }

    async fn write(
        &self,
        path: &DocumentPath,
        content: ByteStream,
        size: u64,
        replace: Replace,
        lock: Option<&str>,
    ) -> DomainResult<Entry> {
        // Nextcloud takes an empty `If-Match` for none at all and would replace anything.
        if matches!(&replace, Replace::Revision(revision) if revision.is_empty()) {
            return Err(error::changed(path));
        }
        // The content can be sent only once, so an expired sign-in has to show before that.
        self.propfind(&path.parent(), "0").await?;
        let credential = self.credentials.current().await?;
        let mut request = self
            .http
            .put(self.address(path))
            .header(CONTENT_LENGTH, size)
            .body(Body::wrap_stream(content));
        request = match &replace {
            Replace::Never => request.header(IF_NONE_MATCH, "*"),
            Replace::Revision(revision) => request.header(IF_MATCH, revision),
        };
        if let Some(token) = lock {
            request = request.header("If", format!("(<{token}>)"));
        }
        let response = send(&self.server.name, sign(request, &credential)).await?;
        match (response.status(), replace) {
            (status, _) if status.is_success() => {
                let mut entry = self.stat(path).await?;
                // The file may have changed since. What counts is the revision of this content.
                if let Some(revision) = header(&response, "etag") {
                    entry.revision = revision;
                }
                Ok(entry)
            }
            (StatusCode::PRECONDITION_FAILED, Replace::Never) => Err(error::exists(path)),
            (StatusCode::PRECONDITION_FAILED, Replace::Revision(_)) => Err(error::changed(path)),
            (StatusCode::LOCKED, _) => Err(error::locked(path)),
            (StatusCode::NOT_FOUND | StatusCode::CONFLICT, _) => Err(error::missing(path)),
            (status, _) => Err(refused(&self.server.name, status)),
        }
    }

    async fn delete(&self, _path: &DocumentPath) -> DomainResult<()> {
        Err(DomainError::forbidden(format!(
            "Delete files of '{}' there.",
            self.server.name
        )))
    }

    async fn lock(&self, path: &DocumentPath) -> DomainResult<Locking> {
        if !self.has_locks().await? {
            return Ok(Locking::Unsupported);
        }
        let address = self.address(path);
        let response = self
            .ask(|http| {
                http.request(method("LOCK"), &address)
                    .header("Depth", "0")
                    .header("Timeout", LOCK_TIMEOUT)
                    .header(CONTENT_TYPE, "application/xml")
                    .body(LOCK_BODY)
                    .timeout(ANSWER_TIME)
            })
            .await?;
        match response.status() {
            status if status.is_success() => header(&response, "lock-token")
                .map(|token| Locking::Locked(token.trim_matches(['<', '>']).to_owned()))
                .ok_or_else(|| unexpected(&self.server.name, "no lock token")),
            StatusCode::LOCKED => {
                let owner = self.resource(path).await?.lock_owner;
                Ok(Locking::HeldByOther(owner))
            }
            status => Err(refused(&self.server.name, status)),
        }
    }

    async fn refresh_lock(&self, path: &DocumentPath, token: &str) -> DomainResult<()> {
        let address = self.address(path);
        let response = self
            .ask(|http| {
                http.request(method("LOCK"), &address)
                    .header("Depth", "0")
                    .header("Timeout", LOCK_TIMEOUT)
                    .header("If", format!("(<{token}>)"))
                    .timeout(ANSWER_TIME)
            })
            .await?;
        match response.status() {
            status if status.is_success() => Ok(()),
            status if status.is_client_error() => Err(error::locked(path)),
            status => Err(refused(&self.server.name, status)),
        }
    }

    async fn unlock(&self, path: &DocumentPath, token: &str) -> DomainResult<()> {
        let address = self.address(path);
        let response = self
            .ask(|http| {
                http.request(method("UNLOCK"), &address)
                    .header("Lock-Token", format!("<{token}>"))
                    .timeout(ANSWER_TIME)
            })
            .await?;
        let status = response.status();
        // Any other refusal means the lock is gone already.
        if status.is_success() || status.is_client_error() {
            Ok(())
        } else {
            Err(refused(&self.server.name, status))
        }
    }

    async fn resolve(&self, link: &str) -> DomainResult<Option<DocumentPath>> {
        let Some(rest) = self.server.strip(link) else {
            return Ok(None);
        };
        // Only the path and the query of the link count, never its host.
        let Ok(link) = url::Url::parse(&format!("http://link.invalid{rest}")) else {
            return Ok(None);
        };
        match self.server.kind {
            ServerKind::Nextcloud => nextcloud::resolve(self, &link).await,
            ServerKind::OxiCloud => oxicloud::resolve(self, &link).await,
        }
    }
}

pub fn header(response: &Response, name: &str) -> Option<String> {
    let value = response.headers().get(name)?.to_str().ok()?;
    Some(value.to_owned())
}

pub fn method(name: &'static str) -> Method {
    Method::from_bytes(name.as_bytes()).expect("a method name")
}
