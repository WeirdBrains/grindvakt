use crate::config::{self, Config, ConfigPaths, Provider, RecordEntry, RecordType};
use crate::records::{self, AtProvider};
use crate::service::InstallUnits;
use crate::sync::{SyncMode, run_sync};
use crate::vault::{
    ChangePasswordFlow, CredentialEnrollment, RecoverFlow, UnlockContext, VaultInitFlow,
    set_provider_tokens_interactive, tokens_status_interactive, unlock_tokens_interactive,
};
use anyhow::{Context, Result, bail};
use clap::{Args as ClapArgs, Parser, Subcommand};
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "grindvakt",
    version,
    about = "Keeps your DNS records pointing at this computer (DNSimple and DigitalOcean)"
)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Manage active DNS provider and tokens
    Provider {
        #[command(subcommand)]
        cmd: ProviderCmd,
    },
    /// Interactively create initial config and encrypted vault
    Init(Init),
    /// Sync every record: A records to this computer's public IPv4, CNAMEs to their targets (idempotent). Never writes with --dry-run. Exit code 0: all fine; 1: some records need attention; 2: nothing could run
    Sync(Sync),
    /// Add, remove or list the DNS records Grindvakt keeps current
    Record {
        #[command(subcommand)]
        cmd: RecordCmd,
    },
    /// Settings file maintenance
    Config {
        #[command(subcommand)]
        cmd: ConfigCmd,
    },
    /// Use 24-word recovery phrase to reset password (rewrap DEK, no token change)
    Recover(Recover),
    /// Change password using current password (rewrap DEK)
    ChangePassword(ChangePassword),
    #[cfg_attr(
        target_os = "linux",
        doc = "Manage systemd --user units and unattended credential"
    )]
    #[cfg_attr(
        target_os = "macos",
        doc = "Manage launchd per-user agent and Keychain unattended credential"
    )]
    #[cfg_attr(
        target_os = "windows",
        doc = "Manage Windows service (SCM) and unattended credential"
    )]
    Service {
        #[command(subcommand)]
        cmd: ServiceCmd,
    },
}

#[derive(ClapArgs, Debug)]
pub struct Common {
    /// Override data dir (defaults to ~/.grindvakt)
    #[arg(long, env = "GRINDVAKT_DATA_DIR")]
    pub data_dir: Option<PathBuf>,
    /// Increase output verbosity
    #[arg(long, global = true, action = clap::ArgAction::Count)]
    pub verbose: u8,
}

#[derive(ClapArgs, Debug)]
pub struct Init {
    #[command(flatten)]
    pub common: Common,
    /// Optional: pre-seed config from this file (TOML); prompts will confirm
    #[arg(long)]
    pub from: Option<PathBuf>,
    /// Sandbox API (dnsimple sandbox)
    #[arg(long)]
    pub sandbox: bool,
}

impl Init {
    pub async fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        config::ensure_data_dir(&paths)?;
        let mut cfg = if let Some(p) = self.from {
            config::read_config(&p)
                .context("Grindvakt could not read the settings file given with --from.")?
        } else {
            Config::default()
        };
        if self.sandbox {
            cfg.providers.get_mut(Provider::Dnsimple).sandbox = true;
        }

        VaultInitFlow::new(&paths, cfg).run_interactive().await
    }
}

#[derive(ClapArgs, Debug)]
pub struct Sync {
    #[command(flatten)]
    pub common: Common,
    /// Do not perform API writes; print intended changes
    #[arg(long)]
    pub dry_run: bool,
    /// Force using only password-unlocked vault; fail if unattended credential is required/missing
    #[arg(long)]
    pub no_unattended: bool,
    /// Sync only this record (full name, or the name relative to its zone). Repeat for more
    #[arg(long = "only", value_name = "NAME")]
    pub only: Vec<String>,
}

impl Sync {
    /// Runs one pass and returns the exit code: 0 when every record is fine, 1 when some need
    /// attention. An error means nothing could run (exit code 2).
    pub async fn run(self) -> Result<u8> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        let cfg = config::load_or_init_config(&paths)
            .context("Grindvakt could not load its settings.")?;
        let specs = cfg
            .select(&self.only)
            .context("Grindvakt could not choose which records to sync.")?;
        if specs.is_empty() {
            bail!(
                "There are no records in {} yet. Add one with: grindvakt record add <name>",
                paths.config_file.display()
            );
        }
        // One run per data dir at a time (service and manual runs).
        let _lock = crate::lock::SingleInstanceLock::acquire_data_dir(&paths.data_dir)?;
        let ctx = UnlockContext {
            paths: &paths,
            allow_unattended: !self.no_unattended,
        };
        let tokens = unlock_tokens_interactive(ctx, &Config::providers_used(&specs)).await?;
        let mode = if self.dry_run {
            SyncMode::DryRun
        } else {
            SyncMode::Apply
        };
        let report = run_sync(&cfg, &specs, tokens, mode).await;
        println!("{report}");
        Ok(report.exit_code())
    }
}

#[derive(Subcommand, Debug)]
pub enum RecordCmd {
    /// Add a record to config.toml (an A record unless --type cname, --target or --link)
    Add(RecordAdd),
    /// Remove a record from config.toml; with --delete-at-provider also delete it at the DNS provider
    Remove(RecordRemove),
    /// List the configured records
    List(RecordList),
}

impl RecordCmd {
    pub async fn run(self) -> Result<()> {
        match self {
            RecordCmd::Add(c) => c.run().await,
            RecordCmd::Remove(c) => c.run().await,
            RecordCmd::List(c) => c.run(),
        }
    }
}

#[derive(ClapArgs, Debug)]
pub struct RecordAdd {
    #[command(flatten)]
    pub common: Common,
    /// Record name: '@' for the zone apex, a label such as 'www', or a full name
    pub name: String,
    /// a or cname (cname when --target or --link is given)
    #[arg(long = "type", value_name = "TYPE")]
    pub record_type: Option<RecordType>,
    /// CNAME target host name
    #[arg(long, conflicts_with = "link")]
    pub target: Option<String>,
    /// CNAME target as a weirdnet-<app>://<name>/<path> link
    #[arg(long)]
    pub link: Option<String>,
    /// Zone, when it differs from the default
    #[arg(long)]
    pub zone: Option<String>,
    /// Provider, when it differs from the default
    #[arg(long)]
    pub provider: Option<Provider>,
    /// TTL in seconds, when it differs from the default
    #[arg(long)]
    pub ttl: Option<u32>,
    /// Show the record that would be added without saving it
    #[arg(long)]
    pub dry_run: bool,
}

impl RecordAdd {
    pub async fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        let mut cfg = config::load_or_init_config(&paths)?;
        let kind = match (self.record_type, &self.target, &self.link) {
            (Some(RecordType::A), Some(_), _) | (Some(RecordType::A), _, Some(_)) => {
                bail!(
                    "An A record has no target; leave out --target and --link, or use --type cname."
                )
            }
            (Some(t), _, _) => t,
            (None, None, None) => RecordType::A,
            _ => RecordType::Cname,
        };
        let mut entry = RecordEntry::a(self.name.trim());
        entry.record_type = kind;
        entry.target = self.target;
        entry.weirdnet_link = self.link;
        entry.zone = self.zone;
        entry.provider = self.provider;
        entry.ttl = self.ttl;
        if kind == RecordType::Cname && entry.target.is_none() && entry.weirdnet_link.is_none() {
            if !std::io::stdin().is_terminal() {
                bail!("A CNAME record needs --target <host> or --link <weirdnet link>.");
            }
            crate::vault::prompt_cname_content(&mut entry)?;
        }
        let content = entry.content_text();
        let spec = records::add(&mut cfg, entry)?;
        let line = format!(
            "{} {} -> {} ({}, ttl {})",
            spec.kind(),
            spec.fqdn,
            content,
            spec.provider,
            spec.ttl
        );
        if self.dry_run {
            println!("Dry run: would add {line}. Nothing was saved.");
            return Ok(());
        }
        config::write_config_edit(&paths, &cfg)?;
        println!("Added {line}.");
        if let Some(missing) = missing_token_hint(&paths, spec.provider) {
            println!("{missing}");
        }
        Ok(())
    }
}

/// A reminder when a record uses a provider other than the ones already in use (its token may
/// not be in the vault yet). Reading the vault needs the password, so this only hints.
fn missing_token_hint(paths: &ConfigPaths, p: Provider) -> Option<String> {
    let cfg = config::load_or_init_config(paths).ok()?;
    let specs = cfg.specs().ok()?;
    let others = specs.iter().filter(|s| s.provider == p).count();
    (others == 1).then(|| {
        format!(
            "This is the first record using {p}. If its token is not in the vault yet, add it with: grindvakt provider token set {}",
            p.as_str()
        )
    })
}

#[derive(ClapArgs, Debug)]
pub struct RecordRemove {
    #[command(flatten)]
    pub common: Common,
    /// The record's full name, or its name relative to the zone
    pub name: String,
    /// Also delete the record at the DNS provider (asks first unless --yes)
    #[arg(long)]
    pub delete_at_provider: bool,
    /// Do not ask before deleting at the provider
    #[arg(long, requires = "delete_at_provider")]
    pub yes: bool,
    /// Show what would be removed without changing anything
    #[arg(long)]
    pub dry_run: bool,
}

impl RecordRemove {
    pub async fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        let mut cfg = config::load_or_init_config(&paths)?;
        let index = cfg
            .find(&self.name)
            .context("Grindvakt did not remove a record.")?;
        let kind = cfg.specs()?[index].provider;
        let provider = if self.delete_at_provider {
            let ctx = UnlockContext {
                paths: &paths,
                allow_unattended: true,
            };
            let (_, token) = unlock_tokens_interactive(ctx, &[kind])
                .await?
                .pop()
                .expect("one provider asked for");
            let token = token.with_context(|| {
                format!("Grindvakt cannot delete the record at {kind} without its token.")
            })?;
            Some(grindvakt_core::provider::build(&cfg, kind, &token)?)
        } else {
            None
        };
        let yes = self.yes;
        let removed = records::remove(&mut cfg, &self.name, provider.as_ref(), self.dry_run, |q| {
            if yes { Ok(true) } else { confirm(q) }
        })
        .await?;
        let fqdn = &removed.spec.fqdn;
        let kind = grindvakt_core::provider_label(kind.as_str());
        let at = match removed.at_provider {
            AtProvider::NotAsked => format!(
                "The record at {kind} was not touched; add --delete-at-provider to delete it there too."
            ),
            AtProvider::NotFound => {
                format!("{kind} has no such record, so nothing was deleted there.")
            }
            AtProvider::WouldDelete { id } => format!("Would delete record id {id} at {kind}."),
            AtProvider::Deleted { id } => format!("Deleted record id {id} at {kind}."),
        };
        if self.dry_run {
            println!("Dry run: would remove {fqdn} from config.toml. {at} Nothing was changed.");
            return Ok(());
        }
        config::write_config_edit(&paths, &cfg)?;
        println!("Removed {fqdn} from config.toml. {at}");
        Ok(())
    }
}

/// Asks a yes/no question on the terminal; anything but y/yes is no. Without a terminal the
/// answer is no (use --yes).
fn confirm(question: &str) -> Result<bool> {
    if !std::io::stdin().is_terminal() {
        bail!(
            "Grindvakt needs a yes before deleting at the provider, and there is no terminal to ask on. Add --yes to confirm."
        );
    }
    print!("{question} ");
    std::io::stdout().flush().ok();
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    Ok(matches!(
        line.trim().to_ascii_lowercase().as_str(),
        "y" | "yes"
    ))
}

#[derive(ClapArgs, Debug)]
pub struct RecordList {
    #[command(flatten)]
    pub common: Common,
    /// Print JSON
    #[arg(long)]
    pub json: bool,
}

impl RecordList {
    pub fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        let cfg = config::load_or_init_config(&paths)?;
        if self.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&records::list_json(&cfg)?)?
            );
        } else if cfg.records.is_empty() {
            println!("No records yet. Add one with: grindvakt record add <name>");
        } else {
            for line in records::list_lines(&cfg)? {
                println!("{line}");
            }
        }
        Ok(())
    }
}

#[derive(Subcommand, Debug)]
pub enum ConfigCmd {
    /// Rewrite a Grindvakt 1.x config.toml in the 2.x [[records]] format (keeps config.toml.v1.bak). Optional: any command that edits the settings does this too
    Migrate {
        #[command(flatten)]
        common: Common,
        /// Print the new file without saving it
        #[arg(long)]
        dry_run: bool,
    },
}

impl ConfigCmd {
    pub fn run(self) -> Result<()> {
        match self {
            ConfigCmd::Migrate { common, dry_run } => {
                let paths = ConfigPaths::resolve(common.data_dir.as_deref())?;
                let cfg = config::load_or_init_config(&paths)?;
                match records::migrated_text(&cfg)? {
                    None => println!(
                        "{} is already in the 2.x format; nothing to do.",
                        paths.config_file.display()
                    ),
                    Some(text) if dry_run => {
                        println!(
                            "Dry run: {} would become:

{text}",
                            paths.config_file.display()
                        )
                    }
                    Some(_) => {
                        config::write_config_edit(&paths, &cfg)?;
                    }
                }
                Ok(())
            }
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum ProviderCmd {
    /// Show the default provider and any records that use another one
    Current {
        #[command(flatten)]
        common: Common,
    },
    /// Set the default provider (used by every record without its own provider)
    Set {
        #[command(flatten)]
        common: Common,
        /// dnsimple or digitalocean
        to: Provider,
    },
    /// List supported providers and token status (prompts to unlock vault)
    List {
        #[command(flatten)]
        common: Common,
    },
    /// Manage provider tokens
    Token {
        #[command(subcommand)]
        cmd: ProviderTokenCmd,
    },
}

#[derive(Subcommand, Debug)]
pub enum ProviderTokenCmd {
    /// Set or replace provider tokens (stored encrypted in the vault), with one password prompt. With no provider named, asks for every provider the records use
    Set {
        #[command(flatten)]
        common: Common,
        /// dnsimple and/or digitalocean
        providers: Vec<Provider>,
    },
}

impl ProviderCmd {
    pub async fn run(self) -> Result<()> {
        match self {
            ProviderCmd::Current { common } => {
                let paths = ConfigPaths::resolve(common.data_dir.as_deref())?;
                let cfg = config::load_or_init_config(&paths)?;
                println!("{}", cfg.provider);
                for s in cfg.specs()?.iter().filter(|s| s.provider != cfg.provider) {
                    println!("  {} uses {}", s.fqdn, s.provider);
                }
                Ok(())
            }
            ProviderCmd::Set { common, to } => {
                let paths = ConfigPaths::resolve(common.data_dir.as_deref())?;
                let mut cfg = config::load_or_init_config(&paths)?;
                cfg.provider = to;
                config::write_config_edit(&paths, &cfg)?;
                println!(
                    "Default provider set to {}. Records with their own provider are unchanged.",
                    cfg.provider
                );
                Ok(())
            }
            ProviderCmd::List { common } => {
                let paths = ConfigPaths::resolve(common.data_dir.as_deref())?;
                let status = tokens_status_interactive(&paths).await?;
                let cur = config::load_or_init_config(&paths)?.provider;
                println!(
                    "supported: dnsimple, digitalocean
default: {}
tokens: dnsimple = {}, digitalocean = {}",
                    cur,
                    if status.dnsimple { "set" } else { "missing" },
                    if status.digitalocean {
                        "set"
                    } else {
                        "missing"
                    }
                );
                Ok(())
            }
            ProviderCmd::Token { cmd } => match cmd {
                ProviderTokenCmd::Set {
                    common,
                    mut providers,
                } => {
                    let paths = ConfigPaths::resolve(common.data_dir.as_deref())?;
                    if providers.is_empty() {
                        let cfg = config::load_or_init_config(&paths)?;
                        providers = Config::providers_used(&cfg.specs()?);
                        if providers.is_empty() {
                            providers.push(cfg.provider);
                        }
                    }
                    providers.sort();
                    providers.dedup();
                    set_provider_tokens_interactive(&paths, &providers).await
                }
            },
        }
    }
}
#[derive(ClapArgs, Debug)]
pub struct Recover {
    #[command(flatten)]
    pub common: Common,
}
impl Recover {
    pub async fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        RecoverFlow::new(&paths).run_interactive().await
    }
}

#[derive(ClapArgs, Debug)]
pub struct ChangePassword {
    #[command(flatten)]
    pub common: Common,
}
impl ChangePassword {
    pub async fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        ChangePasswordFlow::new(&paths).run_interactive().await
    }
}

#[derive(Subcommand, Debug)]
pub enum ServiceCmd {
    /// Print the service and timer units to stdout
    Print(PrintService),
    #[cfg_attr(
        target_os = "linux",
        doc = "Install service and timer units in ~/.config/systemd/user (not enabled)"
    )]
    #[cfg_attr(
        target_os = "macos",
        doc = "Install per-user launch agent under ~/Library/LaunchAgents (not loaded)"
    )]
    #[cfg_attr(
        target_os = "windows",
        doc = "Register manual-start Windows service (does not start)"
    )]
    Install(InstallService),
    #[cfg_attr(
        target_os = "linux",
        doc = "Enroll TPM2-bound unattended credential (seals DEK; prompts for password)"
    )]
    #[cfg_attr(
        target_os = "macos",
        doc = "Enroll Keychain unattended credential (stores DEK; prompts for password)"
    )]
    #[cfg_attr(
        target_os = "windows",
        doc = "Enroll DPAPI machine-scope unattended credential (prompts for password)"
    )]
    EnrollCredential(EnrollCredential),
    /// Internal: run as Windows service (SCM). Not for manual use.
    #[cfg(target_os = "windows")]
    #[command(hide = true)]
    Run(RunService),
    /// Internal (the MSI runs it): restrict the data dir to SYSTEM, Administrators and the
    /// service account. Needs an elevated shell.
    #[cfg(target_os = "windows")]
    #[command(hide = true)]
    RepairAcl(RepairAcl),
}

impl ServiceCmd {
    pub async fn run(self) -> Result<()> {
        match self {
            ServiceCmd::Print(cmd) => cmd.run().await,
            ServiceCmd::Install(cmd) => cmd.run().await,
            ServiceCmd::EnrollCredential(cmd) => cmd.run().await,
            #[cfg(target_os = "windows")]
            ServiceCmd::Run(cmd) => cmd.run().await,
            #[cfg(target_os = "windows")]
            ServiceCmd::RepairAcl(cmd) => cmd.run(),
        }
    }
}

#[derive(ClapArgs, Debug)]
pub struct PrintService {
    #[command(flatten)]
    pub common: Common,
}
impl PrintService {
    pub async fn run(self) -> Result<()> {
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let cfg = config::load_or_init_config(&paths)?;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let exe = std::env::current_exe().context("Grindvakt could not tell where its own program file is, so it cannot set up the service.")?;
        #[cfg(target_os = "linux")]
        {
            let rendered = crate::service::render_units_with(&cfg, &exe, &paths.data_dir)?;
            println!("{}\n\n{}", rendered.service_unit, rendered.timer_unit);
        }
        #[cfg(target_os = "macos")]
        {
            let rendered = crate::service::render_launchd_with(&cfg, &exe, &paths.data_dir)?;
            println!("{}", rendered.plist);
        }
        #[cfg(target_os = "windows")]
        {
            println!("Windows service uses SCM; no unit file to print.");
            println!("Install via: grindvakt service install\nThen start with: sc start Grindvakt");
        }
        Ok(())
    }
}

#[derive(ClapArgs, Debug)]
pub struct InstallService {
    #[command(flatten)]
    pub common: Common,
}
impl InstallService {
    pub async fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        let _cfg = config::load_or_init_config(&paths)?;
        let exe = std::env::current_exe().context("Grindvakt could not tell where its own program file is, so it cannot set up the service.")?;
        InstallUnits::new()
            .install(&_cfg, &exe, &paths.data_dir)
            .await
    }
}

#[derive(ClapArgs, Debug)]
pub struct EnrollCredential {
    #[command(flatten)]
    pub common: Common,
}
impl EnrollCredential {
    pub async fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        let cfg = config::load_or_init_config(&paths)?;
        CredentialEnrollment::new(&paths).enroll(&cfg).await
    }
}

#[cfg(target_os = "windows")]
#[derive(ClapArgs, Debug)]
pub struct RepairAcl {
    #[command(flatten)]
    pub common: Common,
}
#[cfg(target_os = "windows")]
impl RepairAcl {
    pub fn run(self) -> Result<()> {
        let paths = ConfigPaths::resolve(self.common.data_dir.as_deref())?;
        crate::winservice::repair_data_dir(&paths)
    }
}

#[cfg(target_os = "windows")]
#[derive(ClapArgs, Debug)]
pub struct RunService {
    #[command(flatten)]
    pub common: Common,
}
#[cfg(target_os = "windows")]
impl RunService {
    pub async fn run(self) -> Result<()> {
        // Data dir may be overridden; pass-through already occurs via launch arguments when installed.
        crate::winservice::run_service()
    }
}
