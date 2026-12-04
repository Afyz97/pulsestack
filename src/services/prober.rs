use std::error::Error as StdError;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;

use laravel::http::client::reqwest::dns::{Addrs, Name, Resolve, Resolving};
use laravel::http::client::reqwest::redirect::Policy;
use laravel::http::client::{self, Client};
use laravel::prelude::*;
use laravel::task;

use crate::support::outbound::{self, Blocked};

const ATTEMPTS: u32 = 2;
const RETRY_DELAY_MS: i64 = 500;
const MAX_REDIRECTS: usize = 5;
const MAX_ERROR_LENGTH: usize = 255;
const USER_AGENT: &str = concat!("PulseStack/", env!("CARGO_PKG_VERSION"), " (uptime monitor)");

/// What one check of a URL observed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Probe {
    pub is_up: bool,
    pub status_code: Option<u16>,
    pub response_time_ms: Option<u32>,
    pub error: Option<String>,
}

impl Probe {
    fn failed(error: impl Into<String>) -> Self {
        Self {
            is_up: false,
            status_code: None,
            response_time_ms: None,
            error: Some(error.into().chars().take(MAX_ERROR_LENGTH).collect()),
        }
    }
}

/// Sends monitoring probes through a client that can only reach public addresses.
pub struct Prober {
    http: Client,
}

impl Default for Prober {
    fn default() -> Self {
        Self::new()
    }
}

impl Prober {
    pub fn new() -> Self {
        let http = Client::new()
            .connect_timeout(5.seconds())
            .user_agent(USER_AGENT)
            .configure_transport(|transport| {
                transport
                    .dns_resolver(Arc::new(PublicResolver))
                    // A proxy would resolve the hostname itself, out of our resolver's reach...
                    .no_proxy()
                    .redirect(redirect_policy())
            });

        Self { http }
    }

    /// Checks a URL, never taking longer than every attempt's timeout plus the retry delay.
    ///
    /// Dropping the returned future cancels the request in flight, which is how both the
    /// deadline here and a shutting-down scheduler stop a probe.
    pub async fn probe(&self, url: &str, timeout_ms: u32) -> Probe {
        if let Err(blocked) = outbound::check_url(url) {
            return Probe::failed(blocked.to_string());
        }

        let deadline = i64::from(timeout_ms) * i64::from(ATTEMPTS) + RETRY_DELAY_MS * i64::from(ATTEMPTS);

        match task::timeout(deadline.milliseconds(), self.attempts(url, timeout_ms)).await {
            Ok(probe) => probe,
            Err(_) => Probe::failed(format!("Timed out after {timeout_ms} ms")),
        }
    }

    /// Retries only when no response arrived: a 500 is an answer, a dropped connection may be a blip.
    async fn attempts(&self, url: &str, timeout_ms: u32) -> Probe {
        let mut attempt = 1;

        loop {
            let probe = self.attempt(url, timeout_ms).await;

            if probe.is_up || probe.status_code.is_some() || attempt >= ATTEMPTS {
                return probe;
            }

            task::sleep(RETRY_DELAY_MS.milliseconds()).await;
            attempt += 1;
        }
    }

    async fn attempt(&self, url: &str, timeout_ms: u32) -> Probe {
        let started = Instant::now();

        // Streaming stops at the headers: the body, which could be huge, is never downloaded...
        let response = self
            .http
            .get(url)
            .timeout(i64::from(timeout_ms).milliseconds())
            .stream()
            .await;

        let elapsed = u32::try_from(started.elapsed().as_millis()).unwrap_or(u32::MAX);

        match response {
            Ok(response) => {
                let status = response.status();
                let is_up = status.is_success() || status.is_redirection();

                Probe {
                    is_up,
                    status_code: Some(status.as_u16()),
                    response_time_ms: Some(elapsed),
                    error: (!is_up).then(|| format!("Responded with HTTP {status}")),
                }
            }
            Err(error) if error.is_timeout() => Probe::failed(format!("Timed out after {timeout_ms} ms")),
            Err(error) => Probe::failed(root_cause(&error)),
        }
    }
}

/// The innermost error says what actually went wrong ("connection refused"), the outer ones only
/// that a request failed.
fn root_cause(error: &client::Error) -> String {
    let mut cause: &dyn StdError = error;

    while let Some(source) = cause.source() {
        cause = source;
    }

    cause.to_string()
}

fn redirect_policy() -> Policy {
    Policy::custom(|attempt| {
        if attempt.previous().len() >= MAX_REDIRECTS {
            return attempt.error(format!("Stopped after {MAX_REDIRECTS} redirects"));
        }

        match outbound::check_url(attempt.url().as_str()) {
            Ok(_) => attempt.follow(),
            Err(blocked) => attempt.error(blocked),
        }
    })
}

/// Resolves hostnames and refuses the whole answer if any address is not public. The connector
/// then dials exactly the addresses checked here, so a DNS record that changes between the
/// check and the connect (DNS rebinding) can't sneak a private address in.
struct PublicResolver;

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();

        Box::pin(async move {
            let addresses = resolve_public(&host).await?;

            Ok(Box::new(addresses.into_iter()) as Addrs)
        })
    }
}

pub async fn resolve_public(host: &str) -> Result<Vec<SocketAddr>, Box<dyn StdError + Send + Sync>> {
    let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host, 0)).await?.collect();

    if let Some(address) = addresses.iter().find(|address| !outbound::is_public(address.ip())) {
        return Err(Box::new(Blocked::PrivateAddress(address.ip())));
    }

    if addresses.is_empty() {
        return Err(format!("{host} has no addresses").into());
    }

    Ok(addresses)
}
