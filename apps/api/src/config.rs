//! Process configuration, read once from the environment and validated at startup.

use std::net::SocketAddr;

/// Where the API listens unless `REQ_HEALTH_BIND` says otherwise: loopback only, since the first
/// phase is a personal tool without authentication.
const DEFAULT_BIND_ADDR: &str = "127.0.0.1:3000";

/// Validated configuration of the API process.
#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    /// PostgreSQL connection string (`DATABASE_URL`). Never logged: it holds the password.
    pub database_url: String,
}

/// A configuration value that cannot be used.
#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("REQ_HEALTH_BIND must be an address like 127.0.0.1:3000, got {value:?}")]
    InvalidBindAddr { value: String },
    #[error("DATABASE_URL is required (see .env.example)")]
    MissingDatabaseUrl,
}

impl Config {
    /// Reads the configuration from the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    /// Builds the configuration from any key lookup, so tests need not touch the real environment.
    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let value = lookup("REQ_HEALTH_BIND").unwrap_or_else(|| DEFAULT_BIND_ADDR.to_owned());
        let bind_addr = value
            .parse()
            .map_err(|_| ConfigError::InvalidBindAddr { value })?;
        let database_url = lookup("DATABASE_URL")
            .filter(|url| !url.trim().is_empty())
            .ok_or(ConfigError::MissingDatabaseUrl)?;
        Ok(Self {
            bind_addr,
            database_url,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_database(key: &str) -> Option<String> {
        (key == "DATABASE_URL").then(|| "postgres://localhost/req_health".to_owned())
    }

    #[test]
    fn defaults_to_loopback() {
        let config = Config::from_lookup(with_database).unwrap();
        assert_eq!(config.bind_addr.to_string(), DEFAULT_BIND_ADDR);
    }

    #[test]
    fn rejects_an_address_without_port() {
        let result = Config::from_lookup(|key| match key {
            "REQ_HEALTH_BIND" => Some("localhost".to_owned()),
            _ => with_database(key),
        });
        assert!(matches!(result, Err(ConfigError::InvalidBindAddr { .. })));
    }

    #[test]
    fn requires_a_database_url() {
        let result = Config::from_lookup(|_| None);
        assert!(matches!(result, Err(ConfigError::MissingDatabaseUrl)));
    }
}
