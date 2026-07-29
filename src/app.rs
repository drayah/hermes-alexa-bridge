//! Application composition and process startup.

use std::{env, io, net::IpAddr};

use thiserror::Error;
use tokio::net::TcpListener;
use tracing::info;

use crate::infrastructure::adapters::http;

const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_PORT: u16 = 8780;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    pub host: IpAddr,
    pub port: u16,
}

impl Config {
    pub fn from_env() -> Result<Self, ConfigError> {
        let host = env::var("BRIDGE_HOST").unwrap_or_else(|_| DEFAULT_HOST.to_string());
        let port = env::var("BRIDGE_PORT").unwrap_or_else(|_| DEFAULT_PORT.to_string());

        Ok(Self {
            host: host
                .parse()
                .map_err(|_| ConfigError::InvalidHost(host.clone()))?,
            port: port
                .parse()
                .map_err(|_| ConfigError::InvalidPort(port.clone()))?,
        })
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("BRIDGE_HOST must be a valid IP address, got {0}")]
    InvalidHost(String),
    #[error("BRIDGE_PORT must be a valid TCP port, got {0}")]
    InvalidPort(String),
}

#[derive(Debug, Error)]
pub enum RunError {
    #[error("failed to bind bridge listener: {0}")]
    Bind(#[source] io::Error),
    #[error("bridge HTTP server failed: {0}")]
    Serve(#[source] io::Error),
}

pub async fn run(config: Config) -> Result<(), RunError> {
    let listener = TcpListener::bind((config.host, config.port))
        .await
        .map_err(RunError::Bind)?;

    info!(host = %config.host, port = config.port, "bridge listening");

    axum::serve(listener, http::router())
        .await
        .map_err(RunError::Serve)
}

#[cfg(test)]
mod tests {
    use super::{Config, DEFAULT_HOST, DEFAULT_PORT};

    #[test]
    fn safe_defaults_bind_to_loopback() {
        let config = Config {
            host: DEFAULT_HOST.parse().expect("default host should be valid"),
            port: DEFAULT_PORT,
        };

        assert!(config.host.is_loopback());
        assert_eq!(config.port, 8780);
    }
}
