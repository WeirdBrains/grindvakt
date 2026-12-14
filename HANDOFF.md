# Handoff

A running log of finished work, newest first. Each entry says what changed, the commits, the checks run, what was not tested, what is left and what is next.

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
