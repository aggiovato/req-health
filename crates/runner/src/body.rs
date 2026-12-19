//! Reads a response body without ever holding more than the limit in memory.

use reqwest::Response;

/// Why the body could not be read in full.
pub(crate) enum BodyError {
    /// The body is (or announced itself as) longer than the limit.
    TooLarge,
    /// The connection failed while the body was streaming.
    Transport(reqwest::Error),
}

/// The whole body, or an error as soon as it grows past `max_bytes`.
pub(crate) async fn read_capped(
    mut response: Response,
    max_bytes: usize,
) -> Result<Vec<u8>, BodyError> {
    let announced = response
        .content_length()
        .and_then(|length| usize::try_from(length).ok());
    if announced.is_some_and(|length| length > max_bytes) {
        return Err(BodyError::TooLarge);
    }

    let mut body = Vec::with_capacity(announced.unwrap_or(0));
    while let Some(chunk) = response.chunk().await.map_err(BodyError::Transport)? {
        if body.len() + chunk.len() > max_bytes {
            return Err(BodyError::TooLarge);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}
