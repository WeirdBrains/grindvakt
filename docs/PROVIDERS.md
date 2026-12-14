### Providers: DNSimple and DigitalOcean

- Active provider is stored in `~/.grindvakt/config.toml` under `provider = "dnsimple"|"digitalocean"`.
- Provider tokens are stored encrypted in the vault `~/.grindvakt/vault.json` in a canonical JSON form:
  `{ "dnsimple_token": "<string|null>", "digitalocean_token": "<string|null>" }`.
  - Legacy vaults with only `{"dnsimple_token":"..."}` are accepted unchanged.
  - Parsing errors bail out; no silent fallbacks.
  - Switching providers never discards the other token.

CLI
- Show current: `grindvakt provider current`
- Set active: `grindvakt provider set dnsimple|digitalocean`
- Token status: `grindvakt provider list` (prompts to unlock)
- Set token: `grindvakt provider token set dnsimple|digitalocean`

Init flow
- `grindvakt init` prompts for provider selection, then requests the corresponding token.
- DNSimple-only questions (account id and sandbox) are only asked when DNSimple is selected.
- All other prompts (zone, name, TTL, schedule) are unchanged. Enter keeps defaults; `-`/`none` clears where supported.

DigitalOcean behavior
- API base: `https://api.digitalocean.com` (override via `api_base_url` for tests only).
- Only A records are considered; exact name match with safe handling for `@`, relative labels, and FQDN.
- Pagination: page+per_page with a hard cap of 50 pages. We do not follow off-host `next` links.
- Errors: 401/403/429 fail fast; selected 5xx are retried only in DNSimple integration (DO is simple enough to bail).
- Idempotent plan: returns create/update/noop; writes are performed only when not `--dry-run`.

Security
- No tokens on argv/env/logs.
- Vault password and recovery phrase protect the DEK. Recovery rewraps the password without changing tokens.
- Unattended credential (optional) seals the DEK to the machine TPM2 via `systemd-creds`.


CNAME records (`record = "cname"`)
- Both providers support the CNAME the same way (DigitalOcean gets the trailing dot it requires, DNSimple the bare name). The planner refuses a CNAME where other records exist, and an A/AAAA/TXT record where a CNAME exists; nothing is deleted.
- The target comes from `[cname]` in `config.toml`: `target = "home.example.com"`, or `weirdnet_link = "weirdnet-<app>://home.example.com/path"` (the link's host name is the target). The links are parsed by the `weirdnet-schemes` crate; see `grindvakt-core` for the rules.

## Two records where one is expected

Grindvakt keeps exactly one record of the type it manages (A or CNAME) at the name in your settings. If the provider already holds more, it stops and changes nothing, because it cannot know which one is the right one to overwrite. The message names the provider, says how many records it found, and lists each record's id, value and TTL, for example:

```
Error: Grindvakt could not update the A record for www.example.com.

DigitalOcean has 2 A records for www.example.com, but Grindvakt expects at most 1:
  - record id 111: 203.0.113.9 (ttl 300)
  - record id 112: 203.0.113.9 (ttl 300)
Grindvakt will not choose one to overwrite, because it could replace the wrong record, so it changed nothing. They hold the same data, so a DNS lookup shows only one of them, which makes the duplicate easy to miss.
To fix it, open the DigitalOcean DNS dashboard, delete the extra A records so only one remain, then run the sync again.
```

Grindvakt never deletes records itself. Delete the extras in the provider's dashboard (or its API) and run `grindvakt sync` again. A CNAME must be the only record at its name, so a name that already has other records (or a CNAME where an A record is wanted) is refused the same way, with a message saying what to delete.
