# Handoff

A running log of finished work, newest first. Each entry says what changed, the commits, the checks run, what was not tested, what is left and what is next.

## 2026-12-14: TAUR grindvakt-bin 2.0.4-1 published

**What changed**: the recipe from the previous entry is on TAUR. `weirdnet_release.py taur 2.0.4 --dry-run` passed (recipe ok, release files match the PKGBUILD's sha256sums, archive with PKGBUILD and .SRCINFO, taurctl account verified; TAUR had 2.0.3-1), then the real run uploaded it to the WeirdBrains org and reported "TAUR has grindvakt-bin 2.0.4-1".

**Commits**: this entry only. **Checks run**: `taurctl info grindvakt-bin` shows version 2.0.4-1 (maintainer m3talsmith). **Not tested**: installing the package on Arch. **What's left**: none for 2.0.4. **Next**: AAAA records; move build_runner, build_web_compilers and lints forward when jaspr allows `build` 5 and the Pages workflow moves to Dart 3.14.

## 2026-12-14: 2.0.4 published, TAUR recipe bumped

**What changed**: the v2.0.4 release workflow passed on Linux, macOS and Windows and published the release; `weirdnet_release.py assets 2.0.4` reports every installer present (musl tarball, deb, rpm, pkg.tar.zst, SHA256SUMS, macOS arm64 pkg + sha256, Windows MSI + sha256). The site deploy for the release push passed and shows v2.0.4 download links. The TAUR recipe `packaging/arch/grindvakt-bin` is bumped to 2.0.4-1: the tarball sha256 matches the release's SHA256SUMS and the download; LICENSE and README.md sums are unchanged and match the v2.0.4 tag; `.SRCINFO` regenerated; `taur-check 2.0.4` says ready.

**Commits**: this commit (recipe and handoff). **Checks run**: assets, taur-check, sums against the downloads, live site links. **Not tested**: installing the package on Arch. **What's left**: publish the recipe with `taur 2.0.4` (dry run, then for real). **Next**: AAAA records.

## 2026-12-14: 2.0.4 dependency update

**What changed**: grindvakt-core pinned to `=2.0.4` (its own dependency update, published first) and `cargo update`. Yanked lockfile entries fixed: serde/serde_core/serde_derive 1.0.229 to 1.0.230, pin-project-lite 0.2.17 to 0.2.19, weirdnet-keys 0.1.0 to 0.1.2, weirdnet-schemes 0.1.0 to 0.1.1 (no yanked crates left, checked against the crates.io index). Major bumps: `windows` 0.58 to 0.101 (`src/winutil.rs`: `LocalFree` takes `Option<HLOCAL>`), `windows-service` 0.7 to 0.8, `directories` 5 to 6, `sha2` 0.10 to 0.11 (macOS Keychain account id; same digest). Site: `dart pub upgrade` within the existing constraints (9 transitive updates such as archive 4.7.1, http 1.7.0, html 0.15.8). Skipped: build_runner 2.17 (needs `build` 5, which jaspr_builder 0.23.5 does not allow), build_web_compilers 4.10 (needs Dart 3.14; the Pages workflow pins 3.13.7) and lints 6 (new lint infos only, nothing to gain before jaspr moves).

**Commits**: the `deps: update dependencies` commit with this entry, then `release: v2.0.4` (tag v2.0.4).

**Checks run**: Linux: fmt, `cargo check --all-targets --locked`, clippy -D warnings with all features, all tests, release build, plus the release script's checks. Windows VM: exactly the release workflow's Windows gate (fmt check, `cargo check --all-targets --locked`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --all --all-features --locked`) and `cargo build --release --locked`. macOS: fmt, clippy -D warnings with all targets and features, the macOS launchd render tests and the Keychain account-id test. Site: `jaspr build` with Dart 3.13.7 before and after the update gives an identical index.html.

**Not tested**: the isolated-Keychain test on macOS (left to the release workflow, to avoid Keychain activity on a desktop Mac); a real service install on any platform; live DigitalOcean and DNSimple (mocks only).

**What's left / next**: watch the release workflow, check assets, bump the TAUR recipe to 2.0.4 and publish it.

## 2026-12-14: TAUR grindvakt-bin 2.0.3-1 published

**What changed**: the recipe from the previous entry is on TAUR. `weirdnet_release.py taur 2.0.3 --dry-run` passed (recipe ok, release files match the PKGBUILD's sha256sums, archive with PKGBUILD and .SRCINFO, taurctl account verified; TAUR had 1.3.2-1), then the real run uploaded it to the WeirdBrains org and reported "TAUR has grindvakt-bin 2.0.3-1".

**Commits**: this entry only. **Checks run**: `taurctl info grindvakt-bin` shows version 2.0.3-1 (maintainer m3talsmith, org WeirdBrains). **Not tested**: installing the package on Arch. **What's left**: none for 2.0.3. **Next**: AAAA records.

## 2026-12-14: 2.0.3 published, TAUR grindvakt-bin 2.0.3-1

**What changed**: the v2.0.3 release workflow passed on Linux, macOS and Windows and published the release; `weirdnet_release.py assets 2.0.3` reports every installer present (musl tarball, deb, rpm, pkg.tar.zst, SHA256SUMS, macOS arm64 pkg + sha256, Windows MSI + sha256). The TAUR recipe `packaging/arch/grindvakt-bin` is bumped to 2.0.3-1: the tarball sha256 matches the release's SHA256SUMS and the download; LICENSE and README.md sums are from the v2.0.3 tag; `.SRCINFO` regenerated; `taur-check 2.0.3` says ready. The site already shows the 2.0 content (deployed by the release push) with v2.0.3 download links.

**Commits**: this commit (recipe and handoff). **Checks run**: assets, taur-check, sums against the downloads, live site text. **Not tested**: installing the package on Arch. **What's left**: publish the recipe with `taur 2.0.3` (dry run, then for real) from alien-blue. **Next**: none.

## 2026-12-14: 2.0.3, the 2.0.0 release finished (third try)

**What changed**: v2.0.2's Windows gate failed on clippy: `write_config_edit` was imported by `tests/sync_mock.rs` but only used by the Unix-only test, so on Windows it was an unused import under `-D warnings`. The test now calls it by its full path. No product code changed since 2.0.0. 2.0.0, 2.0.1 and 2.0.2 published no installers; this ships as 2.0.3 with grindvakt-core 2.0.3 (no-code lockstep bump).

**Commits**: the test, changelog and handoff commit, then `release: v2.0.3` (tag v2.0.3). **Checks run**: the release script's checks on Linux; on the Windows VM exactly what the workflow runs there (`cargo fmt --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, the full tests), which reproduced the 2.0.2 failure before the fix and passes after; clippy on macOS earlier. **Not tested**: see 2.0.2. **Next**: run the workflow's Windows gate commands on the VM, not only tests, before tagging; I had skipped Windows clippy.

## 2026-12-14: 2.0.2, the 2.0.0 release finished (second try)

**What changed**: v2.0.1's Windows quality gate failed too. My 2.0.1 fix made the first-edit test create its data dir with `ensure_dir_0700`, but on Windows that policy only accepts a dir owned by SYSTEM, Administrators or the service account, and the runner creates it as its own local administrator account, so the dir was refused. The test that writes the config (`the_first_edit_backs_up_and_rewrites_a_1x_config_once`) now runs on Unix and macOS only; the read-only 1.x load test runs everywhere on a plain temp dir. No product code changed since 2.0.0. No 2.0.0 or 2.0.1 installers were published (publish was skipped both times); this ships as 2.0.2 with grindvakt-core 2.0.2 (no-code lockstep bump).

**Commits**: the test, changelog and handoff commit, then `release: v2.0.2` (tag v2.0.2). **Checks run**: the release script's checks on Linux; the whole suite on the Windows VM and clippy on macOS before tagging; then the release workflow. **Not tested**: the config write and v1 backup on Windows (needs a protected data dir; same code path as `init` and `provider set`). **Next**: before tagging, run Windows tests the way CI does (a runner account, not a user profile); the VM passed what CI rejected.

## 2026-12-14: 2.0.1, the 2.0.0 release finished

**What changed**: the v2.0.0 tag was pushed but its release workflow failed in the Windows quality gate: `the_first_edit_backs_up_and_rewrites_a_1x_config_once` (Windows only in effect) wrote into the runner's temp folder, which lacks the protected permissions Grindvakt requires of its data dir on Windows. The Linux and macOS jobs passed and the publish step was skipped, so no 2.0.0 installers exist. The test now creates its own data dir with `fsutil::ensure_dir_0700`; no product code changed. Tags never move, so this ships as 2.0.1 (grindvakt-core 2.0.1, a no-code lockstep bump, is on crates.io). Everything in the 2.0.0 entry below ships in 2.0.1.

**Commits**: the test, changelog and handoff commit, then `release: v2.0.1` (tag v2.0.1), same push.

**Checks run**: the release script's fmt, clippy, tests and release build on Linux; `tests/sync_mock.rs` re-run on the Windows VM (16 pass) before tagging; then the release workflow's gates. **Not tested**: see the 2.0.0 entry. **Next**: when a test touches the data dir, make it create one with `ensure_dir_0700`; Windows requires a protected DACL.

## 2026-12-14: 2.0.0, many records in one setup

**What changed**

- `config.toml` holds any number of records in `[[records]]` (name, `type` a|cname, `target` or `weirdnet_link`, optional `zone`/`provider`/`ttl` over the top-level defaults), with DigitalOcean and DNSimple mixed; DNSimple settings in `[providers.dnsimple]`. Built on grindvakt-core 2.0.0 (`Config`, `sync_all`).
- `sync`: one vault unlock for every provider in use (`unlock_tokens_interactive`, or `tokens_with_dek` for the Windows service), one IPv4 lookup only when there are A records, each zone read once, per-record writes, a per-record summary, exit codes 0/1/2 (`main.rs` maps sync errors to 2, other commands' errors to 1), `--only <name>` (repeatable), and a data-dir lock (`sync.lock`) shared with the Windows service.
- New `record add|remove|list` and `config migrate` (logic in `src/records.rs`). `remove --delete-at-provider` confirms first (`--yes` skips), deletes at the provider, then edits config.toml; duplicates at the provider: lists them, deletes nothing. `--dry-run` on all of them.
- 1.x configs load unchanged; `config::write_config_edit` (used only by editing commands: record add/remove, provider set, config migrate) saves `config.toml.v1.bak` once before writing the 2.x format. `sync` never writes the config.
- `init` asks defaults, then records in a loop, then a token per provider used; `provider token set` takes several providers with one password prompt; `provider set` sets the default.
- systemd unit gains `TimeoutStartSec=5min`; Windows service: 10 s + 25 s per zone budget, logs each record and the summary; MSI service description "Keeps DNS records current on a schedule".
- Docs: README (Records, Upgrading from 1.x, Sync summary and exit codes), `docs/PROVIDERS.md`, `docs/IMPLEMENTATION_NOTES.md`, CHANGELOG with a migration note. Site: "Many records, one setup" card, a 2.x config example and sample summary in Setup, the duplicate example as it appears in the summary ("so only one remains"), CNAME section rewritten for `type = "cname"`.

**Commits**: the 2.0 work and this entry in one commit, then `release: v2.0.0` (tag v2.0.0), same push.

**Checks run**: fmt; clippy -D warnings (all features, all targets) on Linux, on the Windows VM (`cargo clippy` and `cargo test --all-features`, all passing) and on macOS (clippy -D warnings, plus the `service_render_macos`, `schedule_wait` and `sync_mock` tests); the full test suite on Linux; the release script's checks. `tests/sync_mock.rs` was rewritten (16 tests, wiremock DigitalOcean + DNSimple): a mixed-provider pass, a missing token failing only its provider's records (exit 1), nothing able to run (exit 2), duplicates needing attention, `--only` skipping the IP lookup for CNAMEs, dry run with no writes, a Weirdnet link CNAME, invitation links refused, `record add` duplicates, `record remove` (config only, dry run, declined, confirmed delete at DigitalOcean, duplicates at DNSimple), 1.x load without rewrite and backup-once on edit, `config migrate` text, `record list --json`. Grepped the `cfg(target_os)` tests for changed strings (macOS keychain tests keep using `unlock_provider_with_dek`, which is unchanged; the macOS service render tests now build `Config`). A CLI smoke run against a temp data dir covered record add/list/remove, config migrate, the backup, and sync exit 2 without a vault.

**Not tested**: live DigitalOcean and DNSimple; the interactive `init` prompts end to end (no TTY here); the Windows service and macOS launchd agent running a real pass; the macOS Keychain tests (not run on the live Mac to avoid Keychain prompts; the release workflow's macOS gate compiles them).

**What's left**: AAAA records (the core has the hook). **Next**: watch the release workflow, `assets 2.0.0`, TAUR grindvakt-bin 2.0.0-1, check the Pages deploy.

## 2026-12-14: site shows the 1.3.2 error messages

**What changed**: the site (`lib/app.dart`) gains an "Errors that say what to do" feature card and an install-section paragraph with an example of the duplicate-record message and how to fix it. The version and download links were already 1.3.2 (the release script sets `appVersion`). No new release: since v1.3.2 main has only the TAUR recipe and HANDOFF changes, and grindvakt-core only a HANDOFF formatting fix.

**Commits**: this commit (site and handoff), same push.

**Checks run**: the Pages workflow builds the site with its pinned Dart SDK and jaspr_cli, then deploys it; the live page was checked for the new text after the deploy. **Not tested**: a local jaspr build (the local Dart SDK is newer than the site's pinned one, so dependency resolution fails).

**What's left**: none. **Next**: none.

## 2026-12-14: 1.3.2, the 1.3.1 error-message release finished

**What changed**: the 1.3.1 tag was pushed but its release workflow failed in the macOS quality gate: `vault::tests::mac_keychain_wrong_length_is_error` (macOS only, so it did not run on Linux) still matched the old wording "invalid length". The Linux and Windows jobs passed and the publish step was skipped, so no 1.3.1 installers exist. The test now matches the new wording ("credential in the macOS Keychain is damaged"). Tags are never moved, so this ships as 1.3.2 (grindvakt-core 1.3.2, a no-code lockstep bump, is on crates.io). Everything in the 1.3.1 entry below ships in 1.3.2.

**Commits**: the test and changelog commit, then `release: v1.3.2` (tag v1.3.2), same push.

**Checks run**: the release script's fmt, clippy, tests and release build on Linux, then the release workflow's gates on Linux, macOS and Windows. **Not tested**: see the 1.3.1 entry. **Release**: v1.3.2 workflow green on Linux, macOS and Windows; `weirdnet_release.py assets 1.3.2` reports every installer present; TAUR recipe grindvakt-bin bumped to 1.3.2-1 (tarball sha256 from the release's SHA256SUMS, checked against the download). **What's left**: none. **Next**: when a message is reworded, grep for macOS- and Windows-only tests (`#[cfg(target_os = ...)]`) that match the old text, since they do not run on Linux.

## 2026-12-14: plain-language errors (1.3.1)

**What changed**

- A failed run no longer prints "grindvakt failed" with a "Caused by" list. The app prints `Error: <what Grindvakt could not do>` and then the reason and what to do next, each as its own paragraph (`src/report.rs`, used by `main`; the exit status is still 1).
- Messages from settings loading, the vault and password prompts (wrong password, bad recovery phrase, mismatched passwords, no terminal, missing token), the public IP lookup, the schedule checks, the systemd, launchd and Windows service code (including its log lines) and the Keychain and DPAPI credential code were rewritten as plain sentences that say what went wrong, where and what to do.
- Provider failures and the "more than one record" refusal come from grindvakt-core 1.3.1: they name DigitalOcean or DNSimple, the zone and the record, list every duplicate's id, value and TTL, and say to delete the extras in the provider's DNS dashboard and run sync again. Grindvakt still never deletes records. See `docs/PROVIDERS.md`.
- Pinned `grindvakt-core =1.3.1`.

**Commits**: 9f33fc0 (messages, report, tests, docs, changelog); the handoff commit and the `release: v1.3.1` commit (tag v1.3.1) follow in the same push.

**Checks run**: unit tests for `report::render`; `tests/sync_mock.rs` covers a DigitalOcean zone with two identical A records end to end (message text as printed) and the DNSimple refusal; the vault tests cover the missing-token and stale-credential wording. The release script runs fmt, clippy (-D warnings), the full test suite and a release build.

**Not tested**: the Windows service and MSI paths and the macOS Keychain paths were edited as message text only and were not run on those systems (the release workflow builds the MSI and the macOS package); live DigitalOcean and DNSimple.

**Finding behind this work**: a user saw "found 2 A records for <name>, expected at most 1" and could not tell it meant two records at the provider. It was not a 1.3.0 regression: the same refusal exists since 0.7.0 and the zone really had two records. Likely origin, not confirmed against the account: apps 0.3.0 to 0.7.0 asked DigitalOcean for records using the `name` query filter with the relative name, which DigitalOcean does not match (it wants a fully qualified name), so the app could create the record again. 1.0.0 matches names on the client.

**What's left**: nothing for this change. **Next**: a pre-create re-list in grindvakt-core's `apply` as a guard against two writers racing.
