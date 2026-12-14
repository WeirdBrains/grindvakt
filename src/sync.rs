//! One sync pass over the config's records: build a client per provider from the vault's
//! tokens, look up the public IPv4 address when needed, and hand everything to
//! `grindvakt_core::sync::sync_all`.
use crate::config::{Config, Provider, RecordSpec};
use grindvakt_core::ip::{Family, Sources, discover};
use grindvakt_core::provider::AnyProvider;
use secrecy::SecretString;
use std::net::Ipv4Addr;

pub use grindvakt_core::sync::{
    ProviderSet, RecordResult, RecordStatus, SyncMode, SyncReport, sync_all,
};

/// Each provider's token, or why there is none (such as no token stored for it).
pub type ProviderTokens = Vec<(Provider, Result<SecretString, grindvakt_core::Error>)>;

/// A client for every provider in `tokens`; a provider without a token (or whose settings are
/// unusable) fails only its own records.
pub fn build_providers(cfg: &Config, tokens: ProviderTokens) -> ProviderSet<AnyProvider> {
    let mut set = ProviderSet::new();
    for (kind, token) in tokens {
        match token.and_then(|t| grindvakt_core::provider::build(cfg, kind, &t)) {
            Ok(p) => set.insert(kind, p),
            Err(e) => set.unavailable(kind, e),
        }
    }
    set
}

/// This machine's public IPv4 address, from a majority of independent HTTPS sources.
pub async fn public_ipv4() -> grindvakt_core::Result<Ipv4Addr> {
    discover(Family::V4, &Sources::default())
        .await?
        .v4
        .ok_or_else(|| {
            grindvakt_core::Error::NoGlobalAddress(
                "the lookup services did not report a public IPv4 address for this computer. Check that this network has IPv4 internet access".into(),
            )
        })
}

/// Syncs `specs` with the given tokens, looking up the public IPv4 address only when an `A`
/// record is among them.
pub async fn run_sync(
    cfg: &Config,
    specs: &[RecordSpec],
    tokens: ProviderTokens,
    mode: SyncMode,
) -> SyncReport {
    run_sync_with(cfg, specs, tokens, public_ipv4, mode).await
}

/// [`run_sync`] with the IPv4 lookup supplied (tests, or an address the caller already knows).
pub async fn run_sync_with<F>(
    cfg: &Config,
    specs: &[RecordSpec],
    tokens: ProviderTokens,
    ipv4: F,
    mode: SyncMode,
) -> SyncReport
where
    F: AsyncFnOnce() -> grindvakt_core::Result<Ipv4Addr>,
{
    let providers = build_providers(cfg, tokens);
    sync_all(specs, &providers, ipv4, mode).await
}
