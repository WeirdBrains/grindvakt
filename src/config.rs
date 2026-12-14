//! Paths and the config file. The config format itself lives in `grindvakt_core::config`.
use anyhow::{Context, Result, bail};
use std::path::{Path, PathBuf};

use crate::fsutil::{PRIVACY, ensure_dir_0700};

pub use grindvakt_core::config::{
    Config, ConfigFormat, Provider, ProviderSettings, RecordEntry, RecordSpec, RecordType,
    Schedule, normalize_fqdn, v1_backup_path,
};

#[derive(Debug, Clone)]
pub struct ConfigPaths {
    pub data_dir: PathBuf,      // ~/.grindvakt
    pub config_file: PathBuf,   // ~/.grindvakt/config.toml
    pub vault_file: PathBuf,    // ~/.grindvakt/vault.json
    pub credstore_dir: PathBuf, // ~/.config/systemd/user/credstore.encrypted
}

impl ConfigPaths {
    pub fn resolve(override_dir: Option<&Path>) -> Result<Self> {
        let data_dir = if let Some(dir) = override_dir {
            dir.to_path_buf()
        } else {
            default_data_dir()?
        };
        let config_file = data_dir.join(grindvakt_core::config::CONFIG_FILE_NAME);
        let vault_file = data_dir.join(grindvakt_core::vault::VAULT_FILE_NAME);
        let credstore_dir = default_credstore_dir()?;
        Ok(Self {
            data_dir,
            config_file,
            vault_file,
            credstore_dir,
        })
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn home_dir() -> Result<PathBuf> {
    let user_dirs = directories::UserDirs::new()
        .context("Grindvakt could not find your home folder (is the HOME variable set?).")?;
    Ok(user_dirs.home_dir().to_path_buf())
}

#[cfg(target_os = "windows")]
fn program_data_dir() -> Result<PathBuf> {
    // Prefer %PROGRAMDATA% when available; fall back to C:\ProgramData.
    if let Ok(pd) = std::env::var("PROGRAMDATA") {
        Ok(PathBuf::from(pd))
    } else {
        Ok(PathBuf::from(r"C:\ProgramData"))
    }
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn default_data_dir() -> Result<PathBuf> {
    Ok(home_dir()?.join(".grindvakt"))
}

#[cfg(target_os = "windows")]
fn default_data_dir() -> Result<PathBuf> {
    Ok(program_data_dir()?.join("Grindvakt"))
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
fn default_credstore_dir() -> Result<PathBuf> {
    Ok(home_dir()?.join(".config/systemd/user/credstore.encrypted"))
}

#[cfg(target_os = "windows")]
fn default_credstore_dir() -> Result<PathBuf> {
    // Shared credentials directory under ProgramData; readable by SYSTEM, Administrators and NT SERVICE\Grindvakt only.
    Ok(program_data_dir()?.join("Grindvakt").join("credentials"))
}

pub fn ensure_data_dir(paths: &ConfigPaths) -> Result<()> {
    ensure_dir_0700(&paths.data_dir)?;
    Ok(())
}

pub fn load_or_init_config(paths: &ConfigPaths) -> Result<Config> {
    if !paths.config_file.exists() {
        bail!(
            "There is no settings file at {}. Run `grindvakt init` to create your settings and vault.",
            paths.config_file.display()
        );
    }
    read_config(&paths.config_file)
}

pub fn read_config(path: &Path) -> Result<Config> {
    Ok(Config::load(path)?)
}

/// Writes a brand-new config (init).
pub fn write_config_atomic(paths: &ConfigPaths, cfg: &Config) -> Result<()> {
    cfg.save_with(&paths.config_file, PRIVACY)
        .context("Grindvakt could not save its settings file.")?;
    Ok(())
}

/// Saves a config that a command changed. A Grindvakt 1.x file is rewritten in the 2.x
/// `[[records]]` format; before that, the original is copied to `config.toml.v1.bak` (once; an
/// existing backup is kept). Returns the backup path when one was written. `sync` never calls
/// this: only commands that edit the settings do.
pub fn write_config_edit(paths: &ConfigPaths, cfg: &Config) -> Result<Option<PathBuf>> {
    cfg.validate()
        .context("Grindvakt did not save the change because the settings would not be valid.")?;
    let mut backup = None;
    if cfg.format == ConfigFormat::V1 && paths.config_file.exists() {
        let bak = v1_backup_path(&paths.config_file);
        if !bak.exists() {
            let original = std::fs::read(&paths.config_file).with_context(|| {
                format!(
                    "Grindvakt could not read {} to back it up before rewriting it.",
                    paths.config_file.display()
                )
            })?;
            grindvakt_core::fs::atomic_write_private_with(&bak, &original, PRIVACY).with_context(
                || {
                    format!(
                        "Grindvakt could not save a backup of the old settings at {}, so it left them unchanged.",
                        bak.display()
                    )
                },
            )?;
            backup = Some(bak);
        }
    }
    write_config_atomic(paths, cfg)?;
    if let Some(b) = &backup {
        println!(
            "Rewrote {} in the new [[records]] format; the old file is saved as {}.",
            paths.config_file.display(),
            b.display()
        );
    }
    Ok(backup)
}
