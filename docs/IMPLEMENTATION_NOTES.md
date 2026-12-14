### Grindvakt — Implementation Notes

Key components
- [grindvakt-core](https://crates.io/crates/grindvakt-core) (`=X.Y.Z`, same version as the app, from crates.io) provides the engine: providers (DNSimple via the official `dnsimple` crate, DigitalOcean over `reqwest`/rustls) behind a `DnsProvider` trait, plan/apply with ambiguity refusal, IPv4/IPv6 discovery by strict majority, the vault format and crypto, the config file format, private file writes, and the single-instance lock. The app adds the CLI, prompts, OS credential stores and services.
- `src/ip.rs`: `PublicIpConsensus` over `grindvakt_core::ip::discover` (IPv4 only, at least two agreeing sources, non-global answers rejected).
- `src/provider.rs`, `src/sync.rs`: `run_sync` builds a `ProviderSet` with one client per provider that has a token (a provider without one fails only its own records) and runs `grindvakt_core::sync::sync_all` over the selected records: one IPv4 lookup, and only when there are A records; each zone read once through a snapshot; records planned per zone and written one at a time; a `SyncReport` with a result per record and the exit code (0 all fine, 1 some need attention, 2 nothing could run). `--dry-run` plans without writing; duplicates are refused per record.
- `src/records.rs`: `record add|remove|list` and `config migrate` as functions the CLI and tests share. `remove` takes an optional provider and a confirm callback; with a provider it finds the record via `grindvakt_core::sync::find_for_delete` (more than one match: lists them, deletes nothing) and calls `DnsProvider::delete` only after a yes.
- `src/vault.rs`: prompts and unattended credentials around `grindvakt_core::vault`. The vault (`~/.grindvakt/vault.json`) is unchanged from 0.x: provider tokens encrypted with a random 32-byte DEK using XChaCha20-Poly1305 in the canonical JSON shape
  `{ "dnsimple_token": "<string|null>", "digitalocean_token": "<string|null>" }`, with the DEK wrapped by an Argon2id password key and by an HKDF-SHA256 key from a 24-word BIP39 phrase.
- `src/fsutil.rs`: private writes via `grindvakt_core::fs`. Linux/macOS use owner-only modes (`Privacy::CurrentUser`); Windows uses the service-grade protected DACL (`Privacy::ServiceAccount("Grindvakt")`: SYSTEM, Administrators and `NT SERVICE\\Grindvakt`) because the service reads the data directory. `repair_tree` (via `grindvakt_core::fs::repair_private_tree`) re-ACLs a whole tree; the hidden `grindvakt service repair-acl` runs it from the MSI on upgrade, and `service install` runs it too.
- `src/schedule.rs`: the app owns scheduling (the library stores the schedule but never runs it): `OnCalendar` validation through `systemd-analyze` with a heuristic fallback, and the Windows service's supported calendars (`hourly`, `daily`, `*:0/10`) and `compute_wait`.
- `src/service.rs`:
  - Linux: systemd --user oneshot `grindvakt.service` and configurable `grindvakt.timer`. Optional TPM2-bound unattended credential enrollment via `systemd-creds --user encrypt --with-key=host+tpm2` producing `~/.config/systemd/user/credstore.encrypted/grindvakt.dek.enc` and `LoadCredentialEncrypted=` in the unit.
  - macOS: per-user launchd agent `.plist` with `ProgramArguments = [<exe>, sync, --data-dir=...]`, `StartInterval` for interval schedules, and simple StartCalendarInterval mapping for `daily`. Logs to `~/Library/Logs/Grindvakt/`. CLI prints and installs the agent but does not load it.
  - Windows: SCM service under the virtual account `NT SERVICE\\Grindvakt` (service SID type unrestricted), manual start. `service install` updates an existing service's account and config instead of failing. Program data at `%PROGRAMDATA%\\Grindvakt`; service log `service.log` lives there. Unattended credential is a machine‑scoped DPAPI blob at `%PROGRAMDATA%\\Grindvakt\\credentials\\grindvakt.dek.dpapi`. The ProgramData directory is created with a protected DACL (SYSTEM/Administrators/`NT SERVICE\\Grindvakt` only); user‑owned preexisting directories are rejected.
- `src/config.rs`: data paths and config load/save around `grindvakt_core::config::Config` (defaults, `[providers.*]`, `[[records]]`; schedule either `interval_secs`, default 300, or `calendar`). 1.x files load as one record. `write_config_edit` is the only writer used by editing commands: for a 1.x file it first copies the original to `config.toml.v1.bak` (once), then saves the 2.x format. `sync` never writes the config.
- `src/lock.rs`: `grindvakt_core::lock::SingleInstanceLock`. `sync` and the Windows service take `acquire_data_dir` (`sync.lock` in the data dir), so one run per data dir at a time (service/manual).

CLI commands
- `init`: interactive config + vault creation; prints 24-word recovery and requires confirmation echo.
- init asks for the defaults, then records in a loop, then one token per provider the records use. DNSimple-only settings (account id, sandbox) are asked only when a record uses DNSimple.
- `sync`: syncs every record (or those named with `--only`, repeatable), prints the per-record summary and exits 0, 1 or 2; supports `--dry-run` and `--no-unattended`.
- `record add|remove|list`, `config migrate`: edit the record list (`--dry-run` everywhere); `remove --delete-at-provider [--yes]` also deletes at the provider after confirming.
- `provider token set [providers...]`: sets several tokens with one password prompt.
- `recover`: rewrap DEK using recovery phrase to set a new password.
- `change-password`: rewrap DEK using current password.
- `service print|install|enroll-credential`: print/install units and enroll unattended DEK.

Security properties and limits
- No secrets in CLI args, env, or logs; secret prompts require a local TTY.
- Directory 0700 and files 0600, atomic temp+fsync+rename+dir fsync.
- Bounded Argon2id parameters to avoid resource-exhaustion attacks; reject unknown/tampered versions.
- Unattended mode decrypts on this machine+user after enrollment; password-only changes do not revoke access. Use rewrap/rotation to revoke and reseal DEK explicitly. On macOS the DEK is stored in Keychain as a generic password (service=grindvakt, account=grindvakt.dek).
- Timers require a running user manager; linger is not modified.

Testing (to be run on a build host; heavy runs are intentionally skipped here)
- Formatting and lints:
  - `cargo fmt --all -- --check`
  - `cargo clippy --all-targets --all-features -D warnings`
- While grindvakt-core is unreleased, build against a local checkout without committing a `[patch]` (the release script refuses one): `cargo clippy --config 'patch.crates-io.grindvakt-core.path="../grindvakt-core"' ...`
- Unit tests:
  - `cargo test --all`
  - Tests use tempdirs via `--data-dir`; no access to real `~/.grindvakt`.
- Mock DNSimple integration:
  - Providers honor `api_base_url` so tests can run against local mock servers (`tests/sync_mock.rs` uses `wiremock` for DigitalOcean and DNSimple together: mixed-provider passes, missing tokens, exit codes, `--only`, dry runs, Weirdnet link CNAMEs, `record remove --delete-at-provider`, and the 1.x backup-on-edit).

Build/test workflow on a build host
- Set scratch target and clean after:
  - `export CARGO_TARGET_DIR=/path/to/scratch/cargo-target` (fallback `/path/to/alt-scratch/cargo-target`)
  - `cargo build --release && cargo test`
  - `rm -rf "$CARGO_TARGET_DIR"`

Notes
- The `dnsimple` crate APIs used: `new_client`, `identity().whoami()`, `zones().list_zone_records`, `create_zone_record`, `update_zone_record`, `delete_zone_record` (only for `record remove --delete-at-provider`), and `Client::set_base_url` for tests/sandboxing. Pagination is followed; filters match exact name and type A; duplicates are treated as an explicit ambiguity.
- DigitalOcean v2 API used: `GET/POST/PATCH/DELETE /v2/domains/:domain/records` (DELETE only for `record remove --delete-at-provider`). Pagination is page-based and we do not follow off-host next links; a hard cap of 50 pages prevents unbounded scans.
- TTL enforces min 60; default 300.

- Errors are shown by `report::render`: one sentence for what Grindvakt could not do, then the reason as its own paragraph (no "Caused by" list). The wording of provider, settings, vault and IP errors comes from grindvakt-core; the app adds context sentences naming the record or file.
