//! The app's sync pass and record commands against mock DigitalOcean and DNSimple APIs:
//! tokens per provider, partial failure and exit codes, `--only`, dry runs, CNAMEs from
//! Weirdnet links, `record add/remove` (with `--delete-at-provider`) and the 1.x config
//! migration that only happens on edit. Provider details are tested in grindvakt-core.
use grindvakt::config::{
    Config, ConfigFormat, ConfigPaths, Provider, RecordEntry, load_or_init_config, v1_backup_path,
};
use grindvakt::records::{self, AtProvider};
use grindvakt::sync::{ProviderTokens, RecordStatus, SyncMode, run_sync_with};
use secrecy::SecretString;
use serde_json::json;
use std::net::Ipv4Addr;
use tempfile::TempDir;
use wiremock::matchers::{body_json, method, path, path_regex, query_param_is_missing};
use wiremock::{Mock, MockServer, ResponseTemplate};

const IP: &str = "203.0.113.7";

fn config(do_uri: &str, ds_uri: &str) -> Config {
    Config::from_toml_str(&format!(
        r#"
provider = "digitalocean"
zone = "example.com"

[providers.digitalocean]
api_base_url = "{do_uri}"

[providers.dnsimple]
account_id = 1234
api_base_url = "{ds_uri}"

[[records]]
name = "home"

[[records]]
name = "www"
type = "cname"
weirdnet_link = "weirdnet-morph://Home.Example.com/site"

[[records]]
name = "site"
zone = "example.net"
provider = "dnsimple"
type = "cname"
target = "home.example.com"
"#
    ))
    .unwrap()
}

fn tok(s: &str) -> Result<SecretString, grindvakt_core::Error> {
    Ok(SecretString::from(s.to_string()))
}

fn both_tokens() -> ProviderTokens {
    vec![
        (Provider::Digitalocean, tok("do-token")),
        (Provider::Dnsimple, tok("ds-token")),
    ]
}

async fn ip() -> grindvakt_core::Result<Ipv4Addr> {
    Ok(IP.parse().unwrap())
}

fn ds_rec(id: u64, name: &str, kind: &str, content: &str) -> serde_json::Value {
    json!({
        "id": id, "zone_id": "example.net", "parent_id": null, "name": name,
        "content": content, "ttl": 300, "priority": null, "type": kind,
        "regions": null, "system_record": false,
        "created_at": "2020-01-01T00:00:00Z", "updated_at": "2020-01-01T00:00:00Z"
    })
}

fn rl(t: ResponseTemplate) -> ResponseTemplate {
    t.insert_header("X-RateLimit-Limit", "4000")
        .insert_header("X-RateLimit-Remaining", "3999")
        .insert_header("X-RateLimit-Reset", "1700000000")
}

/// DigitalOcean's example.com: home has an old address, www already points at home.
async fn do_zone(server: &MockServer, records: serde_json::Value) {
    Mock::given(method("GET"))
        .and(path("/v2/domains/example.com/records"))
        .and(query_param_is_missing("type"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"domain_records": records, "links": {}})),
        )
        .mount(server)
        .await;
}

async fn do_zone_default(server: &MockServer) {
    do_zone(
        server,
        json!([
            {"id": 10, "type": "A", "name": "home", "data": "198.51.100.4", "ttl": 300},
            {"id": 11, "type": "CNAME", "name": "www", "data": "home.example.com.", "ttl": 300},
        ]),
    )
    .await;
}

/// DNSimple's example.net, holding `records`.
async fn ds_zone(server: &MockServer, records: serde_json::Value) {
    let n = records.as_array().map(|a| a.len()).unwrap_or(0);
    Mock::given(method("GET"))
        .and(path_regex(".*/1234/zones/example.net/records$"))
        .respond_with(rl(ResponseTemplate::new(200).set_body_json(json!({
            "data": records,
            "pagination": {"current_page": 1, "per_page": 100, "total_entries": n, "total_pages": 1}
        }))))
        .mount(server)
        .await;
}

async fn writes(server: &MockServer) -> usize {
    server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.method.as_str() != "GET")
        .count()
}

#[tokio::test]
async fn mixed_providers_in_one_pass() {
    let dos = MockServer::start().await;
    let dss = MockServer::start().await;
    do_zone_default(&dos).await;
    ds_zone(&dss, json!([])).await;
    Mock::given(method("PATCH"))
        .and(path("/v2/domains/example.com/records/10"))
        .and(body_json(json!({"data": IP, "ttl": 300})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"domain_record": {}})))
        .expect(1)
        .mount(&dos)
        .await;
    Mock::given(method("POST"))
        .and(path_regex(".*/1234/zones/example.net/records$"))
        .respond_with(rl(ResponseTemplate::new(201).set_body_json(
            json!({"data": ds_rec(30, "site", "CNAME", "home.example.com")}),
        )))
        .expect(1)
        .mount(&dss)
        .await;
    let cfg = config(&dos.uri(), &dss.uri());
    let specs = cfg.specs().unwrap();
    let report = run_sync_with(&cfg, &specs, both_tokens(), ip, SyncMode::Apply).await;
    let text = report.to_string();
    assert_eq!(report.exit_code(), 0, "{text}");
    assert!(
        matches!(report.results[0].status, RecordStatus::Updated { .. }),
        "{text}"
    );
    assert!(
        matches!(report.results[1].status, RecordStatus::Unchanged),
        "{text}"
    );
    assert!(
        matches!(report.results[2].status, RecordStatus::Created),
        "{text}"
    );
    assert!(text.contains("Public IPv4: 203.0.113.7"), "{text}");
    assert!(text.ends_with("All 3 records are fine."), "{text}");
    println!("{text}");
}

#[tokio::test]
async fn a_missing_token_fails_only_that_providers_records() {
    let dos = MockServer::start().await;
    let dss = MockServer::start().await;
    do_zone(
        &dos,
        json!([
            {"id": 10, "type": "A", "name": "home", "data": IP, "ttl": 300},
            {"id": 11, "type": "CNAME", "name": "www", "data": "home.example.com.", "ttl": 300},
        ]),
    )
    .await;
    let cfg = config(&dos.uri(), &dss.uri());
    let specs = cfg.specs().unwrap();
    let tokens = vec![
        (Provider::Digitalocean, tok("do-token")),
        (
            Provider::Dnsimple,
            Err(grindvakt_core::Error::TokenMissing(Provider::Dnsimple)),
        ),
    ];
    let report = run_sync_with(&cfg, &specs, tokens, ip, SyncMode::Apply).await;
    let text = report.to_string();
    assert_eq!(report.exit_code(), 1, "{text}");
    assert!(report.results[0].status.is_ok() && report.results[1].status.is_ok());
    assert!(
        text.contains("2 of 3 records are fine. 1 needs attention:"),
        "{text}"
    );
    assert!(
        text.contains("grindvakt provider token set dnsimple"),
        "{text}"
    );
    assert!(dss.received_requests().await.unwrap().is_empty());
    assert_eq!(writes(&dos).await, 0);
}

#[tokio::test]
async fn nothing_could_run_is_exit_code_2() {
    let cfg = config("http://127.0.0.1:9", "http://127.0.0.1:9");
    let specs = cfg.specs().unwrap();
    let tokens = vec![
        (
            Provider::Digitalocean,
            Err(grindvakt_core::Error::TokenMissing(Provider::Digitalocean)),
        ),
        (
            Provider::Dnsimple,
            Err(grindvakt_core::Error::TokenMissing(Provider::Dnsimple)),
        ),
    ];
    let report = run_sync_with(&cfg, &specs, tokens, ip, SyncMode::Apply).await;
    assert_eq!(report.exit_code(), 2, "{report}");
}

#[tokio::test]
async fn duplicates_need_attention_with_the_friendly_explanation() {
    let dos = MockServer::start().await;
    let dss = MockServer::start().await;
    do_zone_default(&dos).await;
    ds_zone(
        &dss,
        json!([
            ds_rec(20, "site", "CNAME", "home.example.com"),
            ds_rec(21, "site", "CNAME", "old.example.com"),
        ]),
    )
    .await;
    Mock::given(method("PATCH"))
        .and(path("/v2/domains/example.com/records/10"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"domain_record": {}})))
        .expect(1)
        .mount(&dos)
        .await;
    let cfg = config(&dos.uri(), &dss.uri());
    let specs = cfg.specs().unwrap();
    let report = run_sync_with(&cfg, &specs, both_tokens(), ip, SyncMode::Apply).await;
    let text = report.to_string();
    assert_eq!(report.exit_code(), 1, "{text}");
    assert!(
        matches!(
            report.results[2].status,
            RecordStatus::NeedsAttention { .. }
        ),
        "{text}"
    );
    assert!(
        text.contains("DNSimple has 2 CNAME records for site.example.net"),
        "{text}"
    );
    assert!(
        text.contains("record id 20") && text.contains("record id 21"),
        "{text}"
    );
    assert!(text.contains("so only one remains"), "{text}");
    assert!(!text.contains("Caused by"), "{text}");
    assert_eq!(writes(&dss).await, 0);
    println!("{text}");
}

#[tokio::test]
async fn only_syncs_the_named_records_and_skips_the_ip_lookup_for_cnames() {
    let dos = MockServer::start().await;
    let dss = MockServer::start().await;
    ds_zone(
        &dss,
        json!([ds_rec(20, "site", "CNAME", "home.example.com")]),
    )
    .await;
    let cfg = config(&dos.uri(), &dss.uri());
    let specs = cfg.select(&["site.example.net"]).unwrap();
    assert_eq!(specs.len(), 1);
    let no_ip = async || -> grindvakt_core::Result<Ipv4Addr> {
        panic!("no A record was selected, so the address must not be looked up")
    };
    let report = run_sync_with(&cfg, &specs, both_tokens(), no_ip, SyncMode::Apply).await;
    assert_eq!(report.exit_code(), 0, "{report}");
    assert!(report.ipv4.is_none());
    assert!(dos.received_requests().await.unwrap().is_empty());
    let err = cfg.select(&["nope"]).unwrap_err().to_string();
    assert!(err.contains("no record named \"nope\""), "{err}");
    assert!(err.contains("home.example.com"), "{err}");
}

#[tokio::test]
async fn dry_run_writes_nothing() {
    let dos = MockServer::start().await;
    let dss = MockServer::start().await;
    do_zone_default(&dos).await;
    ds_zone(&dss, json!([])).await;
    let cfg = config(&dos.uri(), &dss.uri());
    let specs = cfg.specs().unwrap();
    let report = run_sync_with(&cfg, &specs, both_tokens(), ip, SyncMode::DryRun).await;
    let text = report.to_string();
    assert_eq!(report.exit_code(), 0, "{text}");
    assert!(
        text.starts_with("Dry run: nothing will be changed."),
        "{text}"
    );
    assert!(matches!(
        report.results[0].status,
        RecordStatus::WouldUpdate { .. }
    ));
    assert!(matches!(
        report.results[2].status,
        RecordStatus::WouldCreate
    ));
    assert_eq!(writes(&dos).await + writes(&dss).await, 0);
}

#[tokio::test]
async fn a_weirdnet_link_cname_is_created_with_the_links_name() {
    let dos = MockServer::start().await;
    let dss = MockServer::start().await;
    do_zone(
        &dos,
        json!([{"id": 10, "type": "A", "name": "home", "data": IP, "ttl": 300}]),
    )
    .await;
    Mock::given(method("POST"))
        .and(path("/v2/domains/example.com/records"))
        .and(body_json(
            json!({"type": "CNAME", "name": "www", "data": "home.example.com.", "ttl": 300}),
        ))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"domain_record": {}})))
        .expect(1)
        .mount(&dos)
        .await;
    let cfg = config(&dos.uri(), &dss.uri());
    let specs = cfg.select(&["www"]).unwrap();
    let report = run_sync_with(&cfg, &specs, both_tokens(), ip, SyncMode::Apply).await;
    assert_eq!(report.exit_code(), 0, "{report}");
    assert!(matches!(report.results[0].status, RecordStatus::Created));
}

#[test]
fn an_invitation_link_is_refused_before_anything_runs() {
    let mut cfg = config("http://127.0.0.1:9", "http://127.0.0.1:9");
    cfg.records[1].weirdnet_link = Some("weirdnet-morph://join/SECRETCODE".into());
    let err = cfg.select(&["www"]).unwrap_err().to_string();
    assert!(err.contains("invitation"), "{err}");
    assert!(!err.contains("SECRETCODE"), "{err}");
    let mut fresh = config("http://127.0.0.1:9", "http://127.0.0.1:9");
    let e = records::add(
        &mut fresh,
        RecordEntry::weirdnet_link("join", "weirdnet-morph://join/SECRETCODE"),
    )
    .unwrap_err();
    assert!(!format!("{e:#}").contains("SECRETCODE"));
}

// ---- record add / remove ----

fn provider(cfg: &Config, p: Provider) -> grindvakt_core::provider::AnyProvider {
    grindvakt::provider::build_provider(cfg, p, &SecretString::from("t".to_string())).unwrap()
}

#[test]
fn record_add_refuses_duplicates_and_cname_next_to_a() {
    let mut cfg = config("http://127.0.0.1:9", "http://127.0.0.1:9");
    let spec = records::add(&mut cfg, RecordEntry::a("vpn").with_ttl(120)).unwrap();
    assert_eq!(spec.fqdn, "vpn.example.com");
    assert_eq!(spec.ttl, 120);
    let n = cfg.records.len();
    let err = format!(
        "{:#}",
        records::add(&mut cfg, RecordEntry::a("vpn.example.com")).unwrap_err()
    );
    assert!(err.contains("listed twice"), "{err}");
    let err = format!(
        "{:#}",
        records::add(&mut cfg, RecordEntry::cname("home", "x.example.org")).unwrap_err()
    );
    assert!(err.contains("both a CNAME and an A record"), "{err}");
    assert_eq!(cfg.records.len(), n);
}

#[tokio::test]
async fn record_remove_only_edits_the_config_by_default() {
    let mut cfg = config("http://127.0.0.1:9", "http://127.0.0.1:9");
    let out = records::remove::<grindvakt_core::provider::AnyProvider, _>(
        &mut cfg,
        "www",
        None,
        false,
        |_| panic!("nothing to confirm"),
    )
    .await
    .unwrap();
    assert_eq!(out.spec.fqdn, "www.example.com");
    assert_eq!(out.at_provider, AtProvider::NotAsked);
    assert_eq!(cfg.records.len(), 2);
}

#[tokio::test]
async fn record_remove_deletes_at_the_provider_after_confirming() {
    let dos = MockServer::start().await;
    do_zone_default(&dos).await;
    Mock::given(method("GET"))
        .and(path("/v2/domains/example.com/records"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "domain_records": [{"id": 11, "type": "CNAME", "name": "www", "data": "home.example.com.", "ttl": 300}],
            "links": {}
        })))
        .mount(&dos)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/v2/domains/example.com/records/11"))
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&dos)
        .await;
    let mut cfg = config(&dos.uri(), "http://127.0.0.1:9");
    let p = provider(&cfg, Provider::Digitalocean);

    // Dry run: says what it would delete, deletes nothing, keeps the record.
    let out = records::remove(&mut cfg, "www", Some(&p), true, |_| panic!("no prompt"))
        .await
        .unwrap();
    assert_eq!(out.at_provider, AtProvider::WouldDelete { id: 11 });
    assert_eq!(cfg.records.len(), 3);

    // Saying no changes nothing.
    let err = records::remove(&mut cfg, "www", Some(&p), false, |_| Ok(false))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("Nothing was deleted"), "{err}");
    assert_eq!(cfg.records.len(), 3);

    let mut asked = String::new();
    let out = records::remove(&mut cfg, "www", Some(&p), false, |q| {
        asked = q.to_string();
        Ok(true)
    })
    .await
    .unwrap();
    assert_eq!(out.at_provider, AtProvider::Deleted { id: 11 });
    assert_eq!(
        asked,
        "Delete CNAME www.example.com -> home.example.com (id 11) at DigitalOcean? This can't be undone. [y/N]"
    );
    assert_eq!(cfg.records.len(), 2);
}

#[tokio::test]
async fn record_remove_with_duplicates_deletes_nothing() {
    let dss = MockServer::start().await;
    ds_zone(
        &dss,
        json!([
            ds_rec(20, "site", "CNAME", "home.example.com"),
            ds_rec(21, "site", "CNAME", "old.example.com"),
        ]),
    )
    .await;
    let mut cfg = config("http://127.0.0.1:9", &dss.uri());
    let p = provider(&cfg, Provider::Dnsimple);
    let err = records::remove(&mut cfg, "site.example.net", Some(&p), false, |_| {
        panic!("must not ask")
    })
    .await
    .unwrap_err();
    let text = grindvakt::report::render(&err);
    assert!(
        text.contains("record id 20") && text.contains("record id 21"),
        "{text}"
    );
    assert!(
        text.contains("deleted nothing and left config.toml as it was"),
        "{text}"
    );
    assert_eq!(cfg.records.len(), 3);
    assert_eq!(writes(&dss).await, 0);
}

// ---- 1.x configs ----

const V1: &str = "provider = \"digitalocean\"\nzone = \"example.com\"\nname = \"home\"\nttl = 300\n\n[schedule]\ninterval_secs = 300\n";

fn paths_with(tmp: &TempDir, text: &str) -> ConfigPaths {
    let paths = ConfigPaths::resolve(Some(tmp.path())).unwrap();
    std::fs::write(&paths.config_file, text).unwrap();
    paths
}

#[test]
fn a_1x_config_loads_without_being_rewritten() {
    let tmp = TempDir::new().unwrap();
    let paths = paths_with(&tmp, V1);
    let cfg = load_or_init_config(&paths).unwrap();
    assert_eq!(cfg.format, ConfigFormat::V1);
    assert_eq!(cfg.specs().unwrap()[0].fqdn, "home.example.com");
    assert_eq!(std::fs::read_to_string(&paths.config_file).unwrap(), V1);
    assert!(!v1_backup_path(&paths.config_file).exists());
}

// Writing the config goes through the app's private-file policy. On Windows that policy only
// accepts a data dir owned by SYSTEM, Administrators or the service (the MSI sets it up), which
// a test's temp dir is not, so this runs on Unix and macOS.
#[cfg(unix)]
#[test]
fn the_first_edit_backs_up_and_rewrites_a_1x_config_once() {
    let tmp = TempDir::new().unwrap();
    let paths = paths_with(&tmp, V1);
    let mut cfg = load_or_init_config(&paths).unwrap();
    records::add(&mut cfg, RecordEntry::cname("www", "home.example.com")).unwrap();
    let bak = grindvakt::config::write_config_edit(&paths, &cfg).unwrap();
    let bak_path = v1_backup_path(&paths.config_file);
    assert_eq!(bak.as_deref(), Some(bak_path.as_path()));
    assert_eq!(std::fs::read_to_string(&bak_path).unwrap(), V1);
    let text = std::fs::read_to_string(&paths.config_file).unwrap();
    assert!(text.starts_with("config_version = 2"), "{text}");
    assert!(text.contains("[[records]]"), "{text}");
    let again = load_or_init_config(&paths).unwrap();
    assert_eq!(again.format, ConfigFormat::V2);
    assert_eq!(again.records.len(), 2);

    // A later edit of a 1.x file (say, the user restored the old one) keeps the first backup.
    std::fs::write(&paths.config_file, V1.replace("home", "other")).unwrap();
    let cfg = load_or_init_config(&paths).unwrap();
    assert_eq!(
        grindvakt::config::write_config_edit(&paths, &cfg).unwrap(),
        None
    );
    assert_eq!(std::fs::read_to_string(&bak_path).unwrap(), V1);
}

#[test]
fn config_migrate_text_is_none_for_2x() {
    let cfg = config("http://a.invalid", "http://b.invalid");
    assert!(records::migrated_text(&cfg).unwrap().is_none());
    let v1 = Config::from_toml_str(V1).unwrap();
    let text = records::migrated_text(&v1).unwrap().unwrap();
    assert!(text.contains("name = \"home\""), "{text}");
}

#[test]
fn record_list_json_shape() {
    let cfg = config("http://a.invalid", "http://b.invalid");
    let v = records::list_json(&cfg).unwrap();
    assert_eq!(v[0]["name"], "home.example.com");
    assert_eq!(v[1]["type"], "CNAME");
    assert_eq!(v[2]["provider"], "dnsimple");
    assert_eq!(records::list_lines(&cfg).unwrap().len(), 3);
}
