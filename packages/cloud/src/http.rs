use std::time::Duration;

use futures_util::StreamExt;
use inkspace_core::{Credential, DomainError, DomainResult, error};
use reqwest::{RequestBuilder, Response, StatusCode};
use serde::de::DeserializeOwned;

/// The largest answer that is kept in memory: a listing, never a file.
const MAX_ANSWER: usize = 32 * 1024 * 1024;
/// How long a request that carries no file may take.
pub const ANSWER_TIME: Duration = Duration::from_secs(30);

/// Adds what proves who is asking.
pub fn sign(request: RequestBuilder, credential: &Credential) -> RequestBuilder {
    match credential {
        Credential::AppPassword(login) => {
            request.basic_auth(&login.username, Some(&login.password))
        }
        Credential::Tokens(tokens) => request.bearer_auth(&tokens.access),
    }
}

/// Sends a request. `server` names the server for people.
pub async fn send(server: &str, request: RequestBuilder) -> DomainResult<Response> {
    request.send().await.map_err(|error| {
        // The address may carry a code or a file name, so it stays out of the log.
        tracing::warn!(server, error = %error.without_url(), "cloud.request.failed");
        error::unavailable(server)
    })
}

pub async fn text(server: &str, response: Response) -> DomainResult<String> {
    let mut body = Vec::new();
    let mut chunks = response.bytes_stream();
    while let Some(chunk) = chunks.next().await {
        let chunk = chunk.map_err(|error| {
            tracing::warn!(server, error = %error.without_url(), "cloud.answer.interrupted");
            error::unavailable(server)
        })?;
        if body.len() + chunk.len() > MAX_ANSWER {
            return Err(unexpected(server, "too large"));
        }
        body.extend_from_slice(&chunk);
    }
    String::from_utf8(body).map_err(|_| unexpected(server, "not text"))
}

pub async fn json<T: DeserializeOwned>(server: &str, response: Response) -> DomainResult<T> {
    let text = text(server, response).await?;
    serde_json::from_str(&text).map_err(|error| unexpected(server, &error.to_string()))
}

/// The error for an answer that no request here expects.
pub fn refused(server: &str, status: StatusCode) -> DomainError {
    match status {
        StatusCode::UNAUTHORIZED => error::sign_in_expired(server),
        StatusCode::FORBIDDEN => DomainError::forbidden(format!("'{server}' does not allow this.")),
        StatusCode::INSUFFICIENT_STORAGE => DomainError::business_rule(
            format!("There is no space left on '{server}'."),
            "STORAGE_FULL",
        ),
        StatusCode::PAYLOAD_TOO_LARGE => DomainError::business_rule(
            format!("The file is larger than '{server}' accepts."),
            "FILE_TOO_LARGE",
        ),
        _ => unexpected(server, status.as_str()),
    }
}

/// An answer that makes no sense, for example from a proxy in front of a server that is down.
pub fn unexpected(server: &str, detail: &str) -> DomainError {
    tracing::warn!(server, detail, "cloud.answer.unexpected");
    error::unavailable(server)
}
