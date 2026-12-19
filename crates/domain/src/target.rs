//! Where a check sends its request: an HTTP(S) URL and a method.

use std::fmt;

use url::Url;

/// A URL the runner may call: absolute, with an `http` or `https` scheme and a host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetUrl(Url);

/// Why a URL cannot be a check's target.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TargetError {
    #[error("not a valid absolute URL: {0}")]
    Malformed(String),
    #[error("only http and https URLs can be checked, got {0:?}")]
    UnsupportedScheme(String),
    #[error("the URL has no host")]
    MissingHost,
    /// `user:password@host`: a check's URL is stored and shown, so it never carries credentials.
    #[error("the URL must not carry a user or password")]
    Credentials,
}

impl TargetUrl {
    /// Parses and validates a target URL.
    pub fn parse(input: &str) -> Result<Self, TargetError> {
        let url =
            Url::parse(input.trim()).map_err(|error| TargetError::Malformed(error.to_string()))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err(TargetError::UnsupportedScheme(url.scheme().to_owned()));
        }
        if url.host_str().is_none_or(str::is_empty) {
            return Err(TargetError::MissingHost);
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(TargetError::Credentials);
        }
        Ok(Self(url))
    }

    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl fmt::Display for TargetUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The HTTP methods a check can use. Read-only ones first (spec §5.1); methods that change data
/// arrive later and never inherit a schedule by default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HttpMethod {
    #[default]
    Get,
    Head,
}

impl HttpMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Head => "HEAD",
        }
    }
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The request a check makes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub method: HttpMethod,
    pub url: TargetUrl,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_http_and_https() {
        assert!(TargetUrl::parse("http://127.0.0.1:3000/health").is_ok());
        assert!(TargetUrl::parse(" https://api.example.com/products ").is_ok());
    }

    #[test]
    fn rejects_credentials_in_the_url() {
        assert_eq!(
            TargetUrl::parse("https://admin:s3cret@api.example.com/"),
            Err(TargetError::Credentials)
        );
        assert_eq!(
            TargetUrl::parse("https://token@api.example.com/"),
            Err(TargetError::Credentials)
        );
    }

    #[test]
    fn rejects_other_schemes() {
        assert_eq!(
            TargetUrl::parse("ftp://example.com/file"),
            Err(TargetError::UnsupportedScheme("ftp".to_owned()))
        );
    }

    #[test]
    fn rejects_relative_urls() {
        assert!(matches!(
            TargetUrl::parse("/products"),
            Err(TargetError::Malformed(_))
        ));
    }
}
