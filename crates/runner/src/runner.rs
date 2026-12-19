//! The HTTP runner: one shared client, one observation per call.

use std::time::Instant;

use req_health_domain::{
    observation::{FailureKind, Observation, ObservedResponse, TransportFailure},
    target::{HttpMethod, Target},
};
use reqwest::{Client, Method, redirect};

use crate::{
    Limits,
    body::{self, BodyError},
    failure,
};

const USER_AGENT: &str = concat!("ReqHealth/", env!("CARGO_PKG_VERSION"));

/// The runner could not be built (for example, the TLS backend failed to initialise).
#[derive(Debug, thiserror::Error)]
pub enum RunnerError {
    #[error("cannot build the HTTP client: {0}")]
    Client(#[from] reqwest::Error),
}

/// Executes checks' requests. Cheap to clone: clones share one connection pool.
#[derive(Debug, Clone)]
pub struct HttpRunner {
    client: Client,
    limits: Limits,
}

impl HttpRunner {
    /// A runner with these limits. Redirects are not followed (the configured endpoint is what is
    /// evaluated, spec §11.3) and proxies from the environment are ignored (they would distort what
    /// is measured).
    pub fn new(limits: Limits) -> Result<Self, RunnerError> {
        let client = Client::builder()
            .user_agent(USER_AGENT)
            .redirect(redirect::Policy::none())
            .no_proxy()
            .build()?;
        Ok(Self { client, limits })
    }

    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Calls the target once and reports what happened. Never panics and never retries: the first
    /// failure is the observation.
    pub async fn observe(&self, target: &Target) -> Observation {
        let started = Instant::now();
        let attempt = tokio::time::timeout(self.limits.timeout, self.perform(target)).await;
        let duration = started.elapsed();

        match attempt {
            Ok(Ok((status, body))) => Observation::Response(ObservedResponse {
                status,
                duration,
                body,
            }),
            Ok(Err((kind, detail))) => Observation::Failure(TransportFailure {
                kind,
                duration,
                detail,
            }),
            Err(_elapsed) => Observation::Failure(TransportFailure {
                kind: FailureKind::Timeout,
                duration,
                detail: format!(
                    "no complete response within {} ms",
                    self.limits.timeout.as_millis()
                ),
            }),
        }
    }

    /// Sends the request and reads the whole body, or says why it could not.
    async fn perform(&self, target: &Target) -> Result<(u16, Vec<u8>), (FailureKind, String)> {
        let response = self
            .client
            .request(method_of(target.method), target.url.as_str())
            .send()
            .await
            .map_err(|error| (failure::classify(&error), failure::describe(error)))?;
        let status = response.status().as_u16();

        match body::read_capped(response, self.limits.max_body_bytes).await {
            Ok(body) => Ok((status, body)),
            Err(BodyError::TooLarge) => Err((
                FailureKind::BodyTooLarge,
                format!(
                    "response body larger than {} bytes",
                    self.limits.max_body_bytes
                ),
            )),
            Err(BodyError::Transport(error)) => {
                Err((failure::classify(&error), failure::describe(error)))
            }
        }
    }
}

fn method_of(method: HttpMethod) -> Method {
    match method {
        HttpMethod::Get => Method::GET,
        HttpMethod::Head => Method::HEAD,
    }
}
