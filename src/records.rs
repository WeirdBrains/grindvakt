//! `record add|remove|list` and `config migrate` as plain functions, so the CLI and the tests
//! share them. Saving the config is left to the caller ([`crate::config::write_config_edit`]).
use crate::config::{Config, ConfigFormat, RecordEntry, RecordSpec};
use anyhow::{Context, Result, bail};
use grindvakt_core::provider::DnsProvider;
use grindvakt_core::provider_label;
use grindvakt_core::sync::find_for_delete;

/// Adds `entry` and returns it with the defaults applied. On an invalid record (such as a
/// duplicate) the config is left as it was.
pub fn add(cfg: &mut Config, entry: RecordEntry) -> Result<RecordSpec> {
    cfg.add_record(entry)
        .context("Grindvakt did not add the record.")?;
    Ok(cfg
        .specs()?
        .pop()
        .expect("the record that was just added is last"))
}

/// What `record remove` did at the DNS provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AtProvider {
    /// Only config.toml was changed (no `--delete-at-provider`).
    NotAsked,
    /// The provider has no such record, so there was nothing to delete.
    NotFound,
    /// Dry run: this record would be deleted.
    WouldDelete { id: u64 },
    /// The record was deleted.
    Deleted { id: u64 },
}

/// The outcome of [`remove`].
#[derive(Debug, Clone)]
pub struct Removed {
    /// The record, with the defaults applied.
    pub spec: RecordSpec,
    /// What happened at the provider.
    pub at_provider: AtProvider,
}

/// Removes the record `query` names from `cfg` (unless `dry_run`). With `provider` set, first
/// deletes the record at the provider after `confirm` approves the question it is given. When the
/// provider has more than one matching record, or the person says no, nothing is deleted and
/// `cfg` is unchanged.
pub async fn remove<P, C>(
    cfg: &mut Config,
    query: &str,
    provider: Option<&P>,
    dry_run: bool,
    confirm: C,
) -> Result<Removed>
where
    P: DnsProvider + ?Sized,
    C: FnOnce(&str) -> Result<bool>,
{
    let index = cfg
        .find(query)
        .context("Grindvakt did not remove a record.")?;
    let spec = cfg.specs()?.swap_remove(index);
    let at_provider = match provider {
        None => AtProvider::NotAsked,
        Some(p) => {
            let label = provider_label(p.name());
            let found = find_for_delete(p, &spec).await.with_context(|| {
                format!(
                    "Grindvakt could not look up {} at {label}, so it deleted nothing and left config.toml as it was.",
                    spec.fqdn
                )
            })?;
            match found {
                None => AtProvider::NotFound,
                Some(r) if dry_run => AtProvider::WouldDelete { id: r.id },
                Some(r) => {
                    let question = format!(
                        "Delete {} {} -> {} (id {}) at {label}? This can't be undone. [y/N]",
                        spec.kind(),
                        spec.fqdn,
                        r.value,
                        r.id
                    );
                    if !confirm(&question)? {
                        bail!("Nothing was deleted, and config.toml was left as it was.");
                    }
                    p.delete(&spec.zone, r.id).await.with_context(|| {
                        format!(
                            "Grindvakt could not delete {} at {label}, so it left config.toml as it was.",
                            spec.fqdn
                        )
                    })?;
                    AtProvider::Deleted { id: r.id }
                }
            }
        }
    };
    if !dry_run {
        cfg.remove_record(index);
    }
    Ok(Removed { spec, at_provider })
}

/// One line per record for `record list`.
pub fn list_lines(cfg: &Config) -> Result<Vec<String>> {
    Ok(cfg
        .specs()?
        .iter()
        .zip(&cfg.records)
        .map(|(s, e)| {
            format!(
                "{:<32} {:<5} {:<40} {:<12} ttl {}",
                s.fqdn,
                s.kind().to_string(),
                e.content_text(),
                s.provider.as_str(),
                s.ttl
            )
        })
        .collect())
}

/// The records as JSON for `record list --json`.
pub fn list_json(cfg: &Config) -> Result<serde_json::Value> {
    let rows: Vec<serde_json::Value> = cfg
        .specs()?
        .iter()
        .zip(&cfg.records)
        .map(|(s, e)| {
            serde_json::json!({
                "name": s.fqdn,
                "zone": s.zone,
                "type": s.kind().to_string(),
                "target": e.target,
                "weirdnet_link": e.weirdnet_link,
                "provider": s.provider.as_str(),
                "ttl": s.ttl,
            })
        })
        .collect();
    Ok(serde_json::Value::Array(rows))
}

/// What `config migrate` would write, or `None` when the file is already in the 2.x format.
pub fn migrated_text(cfg: &Config) -> Result<Option<String>> {
    if cfg.format == ConfigFormat::V2 {
        return Ok(None);
    }
    Ok(Some(cfg.to_toml_string()?))
}
