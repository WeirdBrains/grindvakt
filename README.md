### grindvakt

Secure, user-mode DNS updater for DNSimple and DigitalOcean. Rust CLI with:
- Any number of records in one setup: A records kept at your public IPv4 address and CNAMEs pointing at a host name or a Weirdnet link, across several zones, with DigitalOcean and DNSimple records side by side (see "Records" below)
- Public IPv4 discovery via multiple HTTPS sources and consensus, looked up once per run and only when there are A records
- Idempotent create/update/noop on DNSimple (official crate) and DigitalOcean, each zone read once per run, and a per-record summary at the end
- Local encrypted vault under `~/.grindvakt` with password unlock and 24‑word recovery
- systemd --user oneshot service + configurable timer (no root/system units)
- macOS launchd per-user agent (no autoload; install via CLI). Apple Silicon Macs only; Intel Macs are not supported
- Windows service (manual start) with a DPAPI unattended credential
- One schedule and one service for all records

The DNS engine, vault format and private-file handling live in the
[grindvakt-core](https://crates.io/crates/grindvakt-core) library
([docs](https://docs.rs/grindvakt-core), [repo](https://github.com/WeirdBrains/grindvakt-core)),
which other apps can embed. This app pins `grindvakt-core = "=X.Y.Z"` from crates.io at its own
version X.Y.Z; see `docs/RELEASES.md` for the lockstep release order.

No web UI. No background daemons installed automatically. No live DNS or service changes unless you run commands explicitly (supports `--dry-run`).

Quick start (development)
- Install stable Rust >= 1.99 and systemd (user manager).
- On a build host, prefer scratch target for builds:
  - `export CARGO_TARGET_DIR=/path/to/scratch/cargo-target` (fallback `/path/to/alt-scratch/cargo-target`)
  - Build: `cargo build --release`
  - Test: `cargo test` (heavy; run locally on a build host per notes below)
  - Cleanup after each run: `rm -rf \"$CARGO_TARGET_DIR\"`

Records
- `~/.grindvakt/config.toml` lists the records in `[[records]]` tables. Each has a `name` (`@` for the zone apex, a label such as `www`, or a full name) and a `type` (`a`, the default, or `cname`). `zone`, `provider` and `ttl` are optional per record and fall back to the top-level defaults. Provider settings live in `[providers.dnsimple]` and `[providers.digitalocean]`:
  ```toml
  config_version = 2
  provider = "digitalocean"   # default provider
  zone = "example.com"        # default zone
  ttl = 300                   # default TTL

  [schedule]
  interval_secs = 300

  [providers.dnsimple]
  account_id = 12345          # optional

  [[records]]
  name = "home"               # A record at this computer's public IPv4

  [[records]]
  name = "www"
  type = "cname"
  target = "home.example.com"

  [[records]]
  name = "site"
  zone = "example.net"
  provider = "dnsimple"
  type = "cname"
  weirdnet_link = "weirdnet-morph://home.example.com/site"
  ```
- Manage them from the CLI (every command takes `--dry-run`):
  - `grindvakt record add <name> [--type a|cname] [--target <host> | --link <weirdnet link>] [--zone <zone>] [--provider <provider>] [--ttl <secs>]`
  - `grindvakt record remove <name>` removes it from config.toml only. Add `--delete-at-provider` to delete it at the DNS provider too; Grindvakt shows the record and asks first (`--yes` skips the question). If the provider holds more than one matching record, it lists them and deletes nothing.
  - `grindvakt record list [--json]`
- A record name may appear once. A CNAME cannot be at the zone apex and must be the only record at its name; Grindvakt refuses (and changes nothing) when other records are there.
- CNAME content is exactly one of `target` (a host name) or `weirdnet_link` (a `weirdnet-<app>://<name>/<path>` resource link, whose `<name>` becomes the CNAME target). Only resource links on a first-party `weirdnet-<app>` scheme with a full DNS host name are accepted. Invitation (`join/`, `answer/`) links, user ids, IP addresses, ports and the bare `weirdnet://` scheme are refused with an error that never repeats an invitation code. Nothing is looked up: the target is the link's name, re-read on every run, so editing the link retargets the record.
- AAAA (IPv6) records are not supported yet.

Upgrading from 1.x
- A 1.x `config.toml` (one record in top-level `name`/`record`/`[cname]`) keeps working unchanged: `grindvakt sync` reads it and never rewrites it.
- The first command that edits the settings (`record add`, `record remove`, `provider set`, or `grindvakt config migrate`) rewrites it in the `[[records]]` format above and keeps the original as `config.toml.v1.bak`. `grindvakt config migrate --dry-run` prints the new file without saving it.
- The vault, the unattended credentials and the service names are unchanged; no need to re-enroll or reinstall the service.

Initialize local config and vault
- `grindvakt init` asks for the default provider, zone, TTL and schedule, then for records one at a time ("Add another record?"), then for one API token per provider your records use, a password, and emits a one-time 24-word recovery phrase — record it securely.
- Config file: `~/.grindvakt/config.toml`
- Vault: `~/.grindvakt/vault.json` (encrypted; never edit by hand)

Sync
- `grindvakt sync --dry-run` shows what would change without writing anything.
- `grindvakt sync` unlocks the vault once (password, or the unattended credential) for every provider in use, looks up the public IPv4 address once if there are A records, reads each zone once and writes the records that need it one at a time. A failure in one record does not stop the others. It ends with a summary:
  ```
  Public IPv4: 203.0.113.7

    RECORD            TYPE   NOW               AFTER             RESULT
    home.example.com  A      198.51.100.4      203.0.113.7       updated
    www.example.com   CNAME  home.example.com  home.example.com  no change
    site.example.net  CNAME  (none)            home.example.com  created

  All 3 records are fine.
  ```
- `--only <name>` (repeatable) syncs just those records.
- Exit code 0: every record is fine. 1: some records need attention (each is listed with what to do, such as duplicates to delete at the provider or a missing token). 2: nothing could run (bad settings, the vault could not be opened, or every record failed).
- One run per data directory at a time: the service and a manual `grindvakt sync` never overlap.

Install user service without enabling
- Print service/agent: `grindvakt service print`
- Install service/agent: `grindvakt service install`
- Optional unattended credential enrollment:
  - Linux: TPM2-bound systemd-creds — `grindvakt service enroll-credential` (prompts for password; seals the DEK, not the password)
  - macOS: Keychain generic password (service=grindvakt, account=grindvakt.dek) — `grindvakt service enroll-credential`
  - Linux users: If you enrolled before this fix, rerun `grindvakt service enroll-credential` once to regenerate the encrypted credential with the correct name. Old blobs may cause the service to fail at step CREDENTIALS. macOS users are not affected.
- To enable timer later on Linux (requires active user manager; linger remains unchanged):
  - `systemctl --user enable --now grindvakt.timer`

Windows service
- Manual-start Windows service that runs as its own virtual account, `NT SERVICE\\Grindvakt` (no password; nothing else runs as it).
- Program data directory: `%PROGRAMDATA%\\Grindvakt` (service log `service.log` is written here; if the service cannot write it, the reason goes to the Application event log, source `Grindvakt`).
- Unattended credential (machine-scoped DPAPI) path: `%PROGRAMDATA%\\Grindvakt\\credentials\\grindvakt.dek.dpapi`.
- Service arguments pass `--data-dir=\"%PROGRAMDATA%\\Grindvakt\"`; for unattended service runs, `--data-dir` is effectively fixed to ProgramData and not configurable.
- Install service: `grindvakt service install` (does not start it). Start later with `sc start Grindvakt`.
- Setup after the MSI (elevated shell): `grindvakt init`, then `grindvakt service enroll-credential`, then `sc start Grindvakt`. The MSI puts `grindvakt` on the system PATH.
- The service restarts 60 s after a crash. An MSI upgrade starts it again if it was running before.
- Enroll unattended credential: `grindvakt service enroll-credential` (requires elevated Administrator; seals the DEK with machine‑scope DPAPI).
- The ProgramData folder, vault and credential have a protected DACL allowing only SYSTEM, Administrators and `NT SERVICE\\Grindvakt`. User‑owned folders are rejected. Upgrades/uninstall preserve ProgramData contents. Upgrading from 1.1.x moves the service off LocalService and re-ACLs the files it left (the MSI does it; so does `grindvakt service install`).
- MSI packaging does not auto‑start services or background tasks; no activation occurs until you run explicit commands.

Important security limits
- The vault encrypts provider tokens using a random DEK (XChaCha20-Poly1305). The DEK is wrapped independently by an Argon2id key (from your password) and by an HKDF-SHA256 key (from your 24-word recovery). Recovery unlocks the existing vault to reset the password; losing both vault + recovery requires reissuing the token.
- Files and directory permissions are enforced (0700 dir, 0600 files) with atomic write + fsync+rename.
- No secrets on command line, env, or logs. Password prompts require a local terminal/TTY.
- Unattended mode: on Linux (systemd-creds) or macOS (Keychain). Changing only the password does not revoke the sealed DEK; use rewrap/rotation to revoke and reseal.
- Timers do not run when the user manager is not running (linger stays OFF). On macOS, launch agents are per-user and not auto-loaded by the installer.
- KDF defaults: Argon2id with 64 MiB memory, 3 iterations, p=1; bounded and validated at load.

Testing and validation (not run in cloud)
- Heavy builds/tests are not executed in this cloud environment per user request. Parent will run:
  - `cargo fmt --all -- --check`
  - `cargo clippy --all-targets --all-features -D warnings`
  - `cargo test` (with mock DNSimple server; no live DNS)
- Use `--data-dir` to point tests to tempdirs; never touches real `~/.grindvakt`.

License
- BSD-3-Clause; see `LICENSE`. The grindvakt-core library is BSD-3-Clause too.



## Providers

- Show the default provider (and records that use another): `grindvakt provider current`
- Set the default provider: `grindvakt provider set dnsimple|digitalocean` (records with their own `provider` are unchanged)
- List providers and token status: `grindvakt provider list` (prompts to unlock vault)
- Set provider tokens: `grindvakt provider token set [dnsimple] [digitalocean]` (one password prompt; with no provider named, asks for every provider the records use)

Security: one token per provider, encrypted in the vault; DigitalOcean and DNSimple tokens are kept side by side. No secrets are printed or stored on argv/env.

macOS service (Apple Silicon only)
- The `.pkg` installs only on Apple Silicon (M1 or later) Macs and refuses Intel Macs.
- Print agent: `grindvakt service print` (shows the user LaunchAgent .plist)
- Install agent: `grindvakt service install` (writes to `~/Library/LaunchAgents/com.weirdbrains.grindvakt.plist`, does not load/enable)
- Load later: `launchctl load ~/Library/LaunchAgents/com.weirdbrains.grindvakt.plist`
- Logs: `~/Library/Logs/Grindvakt/{grindvakt.out.log,grindvakt.err.log}` after load.
