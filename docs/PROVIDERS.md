### Providers: DNSimple and DigitalOcean

- One setup can use both. The default provider is `provider = "dnsimple"|"digitalocean"` at the top of `~/.grindvakt/config.toml`; a record with its own `provider = ...` uses that one instead.
- Provider settings live in their own tables (old 1.x top-level keys still load and move here when the file is rewritten):
  ```toml
  [providers.dnsimple]
  account_id = 12345   # optional; looked up from the token when left out
  sandbox = false      # DNSimple's sandbox API

  [providers.digitalocean]
  # nothing to set; api_base_url exists on both for tests only
  ```
- Provider tokens are stored encrypted in the vault `~/.grindvakt/vault.json`, one per provider, in a canonical JSON form:
  `{ "dnsimple_token": "<string|null>", "digitalocean_token": "<string|null>" }`.
  - Legacy vaults with only `{"dnsimple_token":"..."}` are accepted unchanged.
  - Parsing errors bail out; no silent fallbacks.
  - Changing the default provider never discards the other token.

CLI
- Show the default (and records using another provider): `grindvakt provider current`
- Set the default: `grindvakt provider set dnsimple|digitalocean`
- Token status: `grindvakt provider list` (prompts to unlock)
- Set tokens: `grindvakt provider token set [dnsimple] [digitalocean]` (one password prompt; no argument means every provider the records use)

Sync
- `grindvakt sync` unlocks the vault once and takes the token of every provider the selected records use. A provider without a token fails only its own records (the summary says `Add one with: grindvakt provider token set <provider>`); the others still sync.
- Each zone is read once per run (one paged listing of the whole zone), then each record is planned against that listing and written on its own. When a provider answers "slow down" (HTTP 429), its remaining records are skipped for this run and the summary says so.

Init flow
- `grindvakt init` asks for the default provider, zone, TTL and schedule, then for records one at a time (name, type, CNAME content, zone, provider), then for a token for each provider the records use.
- DNSimple-only questions (account id and sandbox) are only asked when a record uses DNSimple. Enter keeps defaults; `-`/`none` clears where supported.

DigitalOcean behavior
- API base: `https://api.digitalocean.com` (override via `api_base_url` for tests only).
- Exact name match with safe handling for `@`, relative labels, and FQDN.
- Pagination: page+per_page with a hard cap of 50 pages. We do not follow off-host `next` links.
- Errors: 401/403/429 fail fast; selected 5xx are retried only in DNSimple integration (DO is simple enough to bail).
- Idempotent plan: returns create/update/noop; writes are performed only when not `--dry-run`.

Security
- No tokens on argv/env/logs.
- Vault password and recovery phrase protect the DEK. Recovery rewraps the password without changing tokens.
- Unattended credential (optional) seals the DEK to the machine TPM2 via `systemd-creds`.

CNAME records (`type = "cname"`)
- Both providers support the CNAME the same way (DigitalOcean gets the trailing dot it requires, DNSimple the bare name). The planner refuses a CNAME where other records exist, and an A/AAAA/TXT record where a CNAME exists; nothing is deleted.
- The target is the record's `target = "home.example.com"`, or `weirdnet_link = "weirdnet-<app>://home.example.com/path"` (the link's host name is the target). The links are parsed by the `weirdnet-schemes` crate; see `grindvakt-core` for the rules.

## Two records where one is expected

Grindvakt keeps exactly one record of the type it manages (A or CNAME) at each name in your settings. If the provider already holds more, it changes nothing for that record, because it cannot know which one is the right one to overwrite; the other records still sync, and the run exits with code 1. The summary names the provider, says how many records it found, and lists each record's id, value and TTL, for example:

```
1 of 2 records are fine. 1 needs attention:

  www.example.com (A):
    DigitalOcean has 2 A records for www.example.com, but Grindvakt expects at most 1:
      - record id 111: 203.0.113.9 (ttl 300)
      - record id 112: 203.0.113.9 (ttl 300)
    Grindvakt will not choose one to overwrite, because it could replace the wrong record, so it changed nothing. They hold the same data, so a DNS lookup shows only one of them, which makes the duplicate easy to miss.
    To fix it, open the DigitalOcean DNS dashboard, delete the extra A records so only one remains, then run the sync again.
```

Syncing never deletes records. Delete the extras in the provider's dashboard (or its API) and run `grindvakt sync` again. A CNAME must be the only record at its name, so a name that already has other records (or a CNAME where an A record is wanted) is refused the same way, with a message saying what to delete.

The only command that deletes at a provider is `grindvakt record remove <name> --delete-at-provider`, which shows the record and asks before deleting it. When the provider holds more than one matching record it lists them, deletes nothing, and leaves config.toml as it was.
