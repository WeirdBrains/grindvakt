//! DNS providers, from `grindvakt_core::provider`.
use crate::config::{Config, Provider};
use anyhow::Result;
use secrecy::SecretString;

pub use grindvakt_core::provider::{AnyProvider, DnsProvider};

/// Builds a client for provider `kind` with `token` and the config's settings for it.
pub fn build_provider(cfg: &Config, kind: Provider, token: &SecretString) -> Result<AnyProvider> {
    Ok(grindvakt_core::provider::build(cfg, kind, token)?)
}
