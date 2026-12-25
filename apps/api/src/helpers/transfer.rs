//! File content in and out. Transfers have no deadline as a whole, but a client that stops sending
//! loses its connection.

use std::io::{self, ErrorKind};
use std::time::Duration;

use axum::body::{Body, BodyDataStream};
use axum::http::header::CONTENT_LENGTH;
use axum::http::{HeaderMap, StatusCode};
use futures_util::{StreamExt, stream};
use inkspace_core::{ByteStream, DomainResult};
use inkspace_middleware::HttpError;

use crate::helpers::auth::Session;

/// How long a client may send nothing.
const PATIENCE: Duration = Duration::from_secs(60);

pub fn size(headers: &HeaderMap) -> Result<u64, HttpError> {
    headers
        .get(CONTENT_LENGTH)
        .and_then(|size| size.to_str().ok()?.parse().ok())
        .ok_or_else(|| {
            HttpError::status(
                StatusCode::LENGTH_REQUIRED,
                "The size of the file is missing (Content-Length).",
                "LENGTH_REQUIRED",
            )
        })
}

pub fn content(body: Body) -> ByteStream {
    Box::pin(stream::unfold(Some(body.into_data_stream()), next))
}

/// [`content`] of somebody whose session can end before the body does. The last piece follows only
/// after another check, so nothing gets a whole file from a person who was signed out.
/// Pass the outcome to [`outcome`].
pub fn content_of(session: &Session, body: Body) -> ByteStream {
    let state = Some((content(body), None, session.clone()));
    Box::pin(stream::unfold(state, async |state| {
        let (mut content, mut held, session) = state?;
        loop {
            match content.next().await {
                Some(Ok(piece)) => {
                    if let Some(earlier) = held.replace(piece) {
                        return Some((Ok(earlier), Some((content, held, session))));
                    }
                }
                Some(Err(error)) => return Some((Err(error), None)),
                None if session.check().await.is_ok() => return held.map(|last| (Ok(last), None)),
                None => return Some((Err(ErrorKind::ConnectionReset.into()), None)),
            }
        }
    }))
}

/// What became of [`content_of`], or that the session ended.
pub async fn outcome<T>(session: &Session, stored: DomainResult<T>) -> Result<T, HttpError> {
    if stored.is_err() {
        session.check().await?;
    }
    Ok(stored?)
}

async fn next(
    body: Option<BodyDataStream>,
) -> Option<(io::Result<axum::body::Bytes>, Option<BodyDataStream>)> {
    let mut body = body?;
    match tokio::time::timeout(PATIENCE, body.next()).await {
        Ok(Some(Ok(chunk))) => Some((Ok(chunk), Some(body))),
        Ok(Some(Err(error))) => {
            tracing::debug!(error = %error, "api.transfer.interrupted");
            Some((Err(ErrorKind::ConnectionReset.into()), None))
        }
        Ok(None) => None,
        Err(_) => Some((Err(ErrorKind::TimedOut.into()), None)),
    }
}
