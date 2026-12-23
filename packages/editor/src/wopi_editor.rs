use std::sync::Arc;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use futures_util::StreamExt;
use inkspace_core::{DomainError, DomainResult, Editor, EditorAction, EditorInfo};
use inkspace_security::{ClientError, http_client};
use reqwest::Client;
use tokio::sync::Mutex;
use url::Url;
use uuid::Uuid;

use crate::discovery::Discovery;
use crate::proof::Proof;

/// How long to use a discovery document. The WOPI rules advise 12 to 24 hours; asking the editor
/// next door more often costs nothing and notices an update sooner.
const MAX_AGE: Duration = Duration::from_secs(60 * 60);
/// How often an unknown signature may cause a new look at the keys.
const MIN_AGE: Duration = Duration::from_secs(60);
const ANSWER_TIME: Duration = Duration::from_secs(15);
const MAX_DISCOVERY: usize = 4 * 1024 * 1024;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WopiEditorConfig {
    /// Where Inkspace reaches the editor.
    pub url: Url,
    /// Where people reach it.
    pub public_url: Url,
    /// Where the editor reaches the WOPI endpoints of Inkspace, without a trailing `/`.
    pub wopi_url: String,
}

/// The document server.
pub struct WopiEditor {
    config: WopiEditorConfig,
    http: Client,
    discovery: Mutex<Option<(Instant, Arc<Discovery>)>>,
}

impl WopiEditor {
    pub fn new(config: WopiEditorConfig) -> Result<Self, ClientError> {
        Ok(Self {
            http: http_client(config.url.as_str(), None)?,
            config,
            discovery: Mutex::new(None),
        })
    }

    /// Whether the editor itself sent a request. `path` is its path with the query.
    pub async fn verify(&self, proof: &Proof, token: &str, path: &str) -> DomainResult<bool> {
        let url = format!("{}{path}", self.config.wopi_url);
        let is_valid = |discovery: &Discovery| {
            discovery.keys.is_empty() || proof.is_valid(&discovery.keys, token, &url)
        };
        if is_valid(self.discover(MAX_AGE).await?.as_ref()) {
            return Ok(true);
        }
        Ok(is_valid(self.discover(MIN_AGE).await?.as_ref()))
    }

    async fn discover(&self, max_age: Duration) -> DomainResult<Arc<Discovery>> {
        let mut known = self.discovery.lock().await;
        if let Some((at, discovery)) = known.as_ref()
            && at.elapsed() < max_age
        {
            return Ok(Arc::clone(discovery));
        }
        match self.fetch().await {
            Ok(discovery) => {
                let discovery = Arc::new(discovery);
                *known = Some((Instant::now(), Arc::clone(&discovery)));
                Ok(discovery)
            }
            // What it said before is better than nothing while it restarts.
            Err(error) => match known.as_ref() {
                Some((_, discovery)) => Ok(Arc::clone(discovery)),
                None => Err(error),
            },
        }
    }

    async fn fetch(&self) -> DomainResult<Discovery> {
        let failed = |detail: String| {
            tracing::warn!(detail, "editor.discovery.failed");
            DomainError::unavailable(
                "The editor does not answer right now.",
                "EDITOR_UNAVAILABLE",
            )
        };
        let address = format!(
            "{}/hosting/discovery",
            self.config.url.as_str().trim_end_matches('/')
        );
        let response = self
            .http
            .get(address)
            .timeout(ANSWER_TIME)
            .send()
            .await
            .and_then(reqwest::Response::error_for_status)
            .map_err(|error| failed(error.to_string()))?;
        let mut body = Vec::new();
        let mut chunks = response.bytes_stream();
        while let Some(chunk) = chunks.next().await {
            body.extend_from_slice(&chunk.map_err(|error| failed(error.to_string()))?);
            if body.len() > MAX_DISCOVERY {
                return Err(failed("too large".to_owned()));
            }
        }
        Discovery::parse(&String::from_utf8_lossy(&body))
            .ok_or_else(|| failed("not a discovery document".to_owned()))
    }
}

#[async_trait]
impl Editor for WopiEditor {
    async fn action(&self, extension: &str, edit_id: Uuid) -> DomainResult<EditorAction> {
        let discovery = self.discover(MAX_AGE).await?;
        let source = format!("{}/wopi/files/{edit_id}", self.config.wopi_url);
        Ok(discovery.action(extension, &self.config.public_url, &source))
    }

    async fn check(&self) -> DomainResult<EditorInfo> {
        let discovery = Arc::new(self.fetch().await?);
        *self.discovery.lock().await = Some((Instant::now(), Arc::clone(&discovery)));
        let (editable, viewable) = discovery.extensions();
        Ok(EditorInfo {
            address: self
                .config
                .public_url
                .as_str()
                .trim_end_matches('/')
                .to_owned(),
            editable,
            viewable,
        })
    }
}
