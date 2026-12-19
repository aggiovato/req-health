//! Maps a reqwest error to a failure category and a detail safe to show and store.

use std::error::Error as _;

use req_health_domain::observation::FailureKind;

/// The category of a request error. reqwest exposes timeouts and connection errors directly; DNS
/// and TLS problems only show in the error's causes, so they are searched for them. Only the
/// causes: reqwest's own message carries the URL, whose host or path may contain «tls».
pub(crate) fn classify(error: &reqwest::Error) -> FailureKind {
    if error.is_timeout() {
        return FailureKind::Timeout;
    }
    let chain = causes(error).to_ascii_lowercase();
    if chain.contains("dns error") || chain.contains("failed to lookup address") {
        FailureKind::Dns
    } else if chain.contains("certificate") || chain.contains("tls") || chain.contains("handshake")
    {
        FailureKind::Tls
    } else if error.is_connect() {
        FailureKind::Connection
    } else {
        FailureKind::Other
    }
}

/// The error and its causes on one line, without the URL (it may carry a token in its query).
pub(crate) fn describe(error: reqwest::Error) -> String {
    source_chain(&error.without_url())
}

fn source_chain(error: &reqwest::Error) -> String {
    let causes = causes(error);
    if causes.is_empty() {
        error.to_string()
    } else {
        format!("{error}: {causes}")
    }
}

/// The error's causes, without the error itself, joined by `: `.
fn causes(error: &reqwest::Error) -> String {
    let mut text = String::new();
    let mut source = error.source();
    while let Some(cause) = source {
        if !text.is_empty() {
            text.push_str(": ");
        }
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}
