//! File content in and out. Transfers have no deadline as a whole, but a client that stops sending
//! loses its connection.

use std::io::{self, ErrorKind};
use std::time::Duration;

use axum::body::{Body, BodyDataStream};
use axum::http::header::CONTENT_LENGTH;
use axum::http::{HeaderMap, StatusCode};
use futures_util::{StreamExt, stream};
use inkspace_core::ByteStream;
use inkspace_middleware::HttpError;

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
