# Changelog

All notable changes to Grindvakt are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Each release depends on the
[grindvakt-core](https://crates.io/crates/grindvakt-core) version with the same number.

## [Unreleased]

## [2.0.4] - 2026-12-14

### Changed

- Dependencies updated, with grindvakt-core 2.0.4. Yanked versions in the lockfile replaced: serde, serde_core and serde_derive 1.0.229 (now 1.0.230), pin-project-lite 0.2.17 (now 0.2.19), weirdnet-keys 0.1.0 (now 0.1.2) and weirdnet-schemes 0.1.0 (now 0.1.1).
- Major requirement bumps: `windows` 0.58 to 0.101 and `windows-service` 0.7 to 0.8 (Windows only), `directories` 5 to 6, and `sha2` 0.10 to 0.11 (macOS only; the Keychain account name it derives is unchanged). Every other dependency moved to its newest compatible release, and the site's Dart packages took their compatible updates. No change in behavior.

### Added

- Dependency update with grindvakt-core 2.0.4: yanked serde, pin-project-lite, weirdnet-keys and weirdnet-schemes versions replaced; windows 0.101, windows-service 0.8, directories 6, sha2 0.11. No change in behavior.

## [2.0.3] - 2026-12-14

### Fixed

- The 2.0.0, 2.0.1 and 2.0.2 releases each stopped at a Windows quality gate (test-only problems: a temp folder the Windows data-folder check rejects, then an import used only by a Unix-only test), so none published installers. 2.0.3 carries the same changes with those tests fixed; the multi-record support described under 2.0.0 first ships here.

## [2.0.2] - 2026-12-14

### Fixed

- The 2.0.0 and 2.0.1 releases stopped at their Windows test gate (a test wrote its config into a temp folder that the Windows data-folder permission check rejects), so neither published installers. 2.0.2 carries the same changes with that test now running on Linux and macOS only; the multi-record support described under 2.0.0 first ships here.

## [2.0.1] - 2026-12-14

### Fixed

- The 2.0.0 release stopped at its Windows test gate (a test used a temp folder without the protected permissions the Windows data folder needs), so no 2.0.0 installers were published. 2.0.1 carries the same changes with that test fixed; the multi-record support described under 2.0.0 first ships here.

## [2.0.0] - 2026-12-14

### Added

- Many records in one setup. `config.toml` lists records in `[[records]]` tables, each with a `name` and a `type` (`a` or `cname`, with a `target` or `weirdnet_link`); `zone`, `provider` and `ttl` are optional per record and fall back to the top-level defaults. DigitalOcean and DNSimple records can be mixed, across any number of zones.
- `grindvakt record add|remove|list`. `remove` only edits config.toml unless `--delete-at-provider` is given; then it shows the record and asks first (`--yes` skips the question), and if the provider holds more than one matching record it lists them and deletes nothing. `list --json` prints JSON.
- `grindvakt sync --only <name>` (repeatable) syncs just those records.
- `grindvakt config migrate [--dry-run]` rewrites a 1.x config in the new format (optional; editing commands do it too).
- After every sync, a summary with one row per record (what it held, what it holds now, and the result) and a list of the records that need attention and what to do.
- `--dry-run` on every command that changes something.

### Changed (breaking)

- `grindvakt sync` exit codes: 0 when every record is fine, 1 when some records need attention (duplicates at the provider, a missing token, a failed write), 2 when nothing could run (bad settings, the vault could not be opened, or every record failed). 1.x exited 1 for any error.
- Sync unlocks the vault once for every provider in use (one password prompt, or the unattended credential), looks up the public IPv4 address once and only when there are A records, reads each zone once, and writes records one at a time. A failure in one record does not stop the others.
- One lock per data directory (`sync.lock`), so the service and a manual sync never overlap; 1.x locked per record name.
- `grindvakt init` asks for defaults, then records in a loop ("Add another record?"), then a token for each provider the records use. `--from <file>` accepts either config format.
- `grindvakt provider set` now sets the default provider (records with their own `provider` keep it); `provider current` also lists records that use another provider; `provider token set` takes several providers (or none: every provider in use) with one password prompt.
- DNSimple settings move to `[providers.dnsimple]` (`account_id`, `sandbox`).
- The systemd unit gets `TimeoutStartSec=5min`; the Windows service allows 10 s plus 25 s per zone for a pass and logs a line per record and the summary.
- Uses grindvakt-core 2.0.0.

### Migrating from 1.x

- Nothing to do. A 1.x `config.toml` (top-level `name`, `record`, `[cname]`, `account_id`, `sandbox`) keeps loading as one record, and `sync` (including the service) never rewrites it.
- The first command that edits the settings (`record add`, `record remove`, `provider set` or `config migrate`) rewrites the file in the `[[records]]` format and saves the original once as `config.toml.v1.bak` next to it.
- The vault, the unattended credentials (systemd-creds, Keychain, DPAPI), the service and unit names and the data directory are unchanged; no need to re-enroll or reinstall the service.
- Scripts that treated any non-zero exit as "failed" still work; to tell partial problems from total failure, check for 1 versus 2.
- AAAA (IPv6) records are not supported yet.

## [1.3.2] - 2026-12-14

### Fixed

- The 1.3.1 release stopped at its macOS test gate (one macOS-only test still expected the old Keychain error wording), so no 1.3.1 installers were published. 1.3.2 carries the same changes, with that test updated; the plain-language errors described under 1.3.1 first ship here.

## [1.3.1] - 2026-12-14

### Changed

- Errors are printed as plain sentences instead of "grindvakt failed" with a "Caused by" list: one line saying what Grindvakt could not do (for example "Grindvakt could not update the A record for www.example.com."), then the reason and what to do next, such as which records to delete at the provider when there are duplicates. Messages from settings, the vault and password prompts, the public IP lookup, the schedule, the systemd, launchd and Windows services and DigitalOcean and DNSimple failures were all rewritten the same way. Secrets never appear in them.
- When a name has more than one record of the type Grindvakt manages, the message names the provider, lists each record's id, value and TTL, and says to delete the extras in the provider's DNS dashboard and run sync again. Grindvakt still never deletes records itself.
- Uses grindvakt-core 1.3.1.

## [1.3.0] - 2026-11-20

### Added

- CNAME records: `record = "cname"` with a `[cname]` table keeps a CNAME current instead of the
  A record. The target is a host name (`target`) or a Weirdnet resource link
  (`weirdnet_link = "weirdnet-<app>://<name>/<path>"`, whose name becomes the target).
  `grindvakt init` asks for the record type and its content; `sync` and the Windows service
  skip the public IP lookup for a CNAME. Existing configs are unchanged.

## [1.2.0] - 2026-11-12

### Fixed

- Installing an MSI upgrade no longer leaves the Windows service stopped: if it was running
  before the upgrade, it is started again afterwards.

### Changed

- The Windows service runs as its own virtual account, `NT SERVICE\Grindvakt`, instead of
  `NT AUTHORITY\LocalService`. The data dir, vault and credential are readable only by SYSTEM,
  Administrators and that account. Upgrading from 1.1.x re-ACLs the existing files for the new
  account (the MSI does it, as does `grindvakt service install`, which now updates an existing
  service instead of failing). Requires grindvakt-core 1.2.0.
- The MSI is built with WiX Toolset 7.0.1 (was 3.14.1).
- Releases use the shared WeirdBrains release script (`scripts/weirdnet_release.py` with
  `release.toml`) instead of `scripts/release/release.py`. The grindvakt-core lockstep checks
  are unchanged: the crate must be on crates.io first, and Cargo.lock must match its checksum.

## [1.1.4] - 2026-11-12

### Fixed

- The Windows .msi pointed the service at `C:\Grindvakt` instead of `%PROGRAMDATA%\Grindvakt`,
  so the service never found the config that `grindvakt init` writes. The installer now creates
  and uses `%PROGRAMDATA%\Grindvakt`. If you moved your config and vault to `C:\Grindvakt` to
  work around this, move `config.toml` and `vault.json` back to `%PROGRAMDATA%\Grindvakt`.
- Windows service runs on an interval are now `interval_secs` apart, not 60 s more.
- The Windows service log has no terminal color codes and records start, stop and the data dir.
- When the Windows service cannot write `service.log`, it says why in the Application event log
  (source `Grindvakt`) instead of failing silently.

### Changed

- The Windows service restarts 60 s after a crash (the MSI and `grindvakt service install`
  both set this) and has a description.
- The .msi adds the install folder to the system PATH, so `grindvakt` works in a new shell.
- Release and Pages workflows use actions/checkout 7.0.1 (without persisted credentials),
  softprops/action-gh-release 3.0.4, dart-lang/setup-dart 1.8.2 and actions/deploy-pages
  5.0.1, all pinned to commit SHAs.
- Depends on grindvakt-core 1.1.4 (pinned `=1.1.4`), which has no library changes.

## [1.1.3] - 2026-11-12

### Changed

- The macOS .pkg is Apple Silicon only. It sets `hostArchitectures="arm64"` and has an
  installation check that stops on Intel Macs with "Apple silicon required". Intel Macs are
  not supported. The packaging script refuses a binary that is not thin arm64 and checks the
  built pkg for these settings.
- README, packaging docs, the site and the release notes say Apple Silicon only.
- Depends on grindvakt-core 1.1.3 (pinned `=1.1.3`), which has no library changes.

## [1.1.2] - 2026-11-12

### Changed

- The macOS .pkg installs the license at `/usr/local/share/doc/grindvakt/LICENSE` and shows
  it in a License pane. The Windows .msi installs `LICENSE.txt` next to `grindvakt.exe` and
  shows it in the setup wizard. Both packaging scripts check the built installer for it.
- Release and Pages workflows use least-privilege `permissions:` and actions pinned to
  commit SHAs. Only the final publish job can write to the release; the macOS and Windows
  builds hand their installers to it as artifacts.
- Depends on grindvakt-core 1.1.2 (pinned `=1.1.2`), which has no library changes.

## [1.1.1] - 2026-11-11

### Changed

- Grindvakt is now open source under the BSD-3-Clause license (`LICENSE`), the same as
  grindvakt-core, and the repository is public. Package metadata declares BSD-3-Clause, and
  the Linux packages ship the license text.
- Depends on grindvakt-core 1.1.1 (pinned `=1.1.1`), which has no library changes.

## [1.1.0] - 2026-11-11

### Changed

- Depends on grindvakt-core 1.1.0 (pinned `=1.1.0`), which adds CNAME records for library
  users.
- `grindvakt sync` now refuses to write an A record at a name that is a CNAME, and says which
  target the CNAME points to, instead of creating a record beside it. Nothing is deleted.

## [1.0.0] - 2026-11-11

### Changed

- The DNS engine, vault format, config format and private-file handling now come from the
  grindvakt-core 1.0.0 crate on crates.io, pinned with `=1.0.0`.
- Scheduling stays in the app: calendar validation and the Windows service wait logic live in
  `src/schedule.rs`, and their tests run on every platform.
- Windows keeps the service-grade ACL policy (SYSTEM, Administrators, LocalService) for the data
  directory; Linux and macOS keep owner-only files.
- Minimum Rust version is 1.99.
- `scripts/release/release.py` enforces version lockstep: it refuses to release or resume unless
  grindvakt-core X.Y.Z is published on crates.io, pinned as `=X.Y.Z`, and locked with the
  crates.io checksum.

### Fixed

- DigitalOcean lookups match record names on the client, so records are found reliably.

### Compatibility

- Config and vault files are unchanged: vaults written by 0.x open in 1.0.0 and the other way
  around.
