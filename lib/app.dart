import 'package:jaspr/jaspr.dart';
import 'package:jaspr/dom.dart';

const String appVersion = '2.0.4';

class Grindvakt extends StatelessComponent {
  const Grindvakt({super.key});

  @override
  Component build(BuildContext context) {
    return div(classes: 'page', [
      // Load external CSS built with the site.
      link(href: '/styles.css', attributes: {'rel': 'stylesheet'}),
      header(classes: 'site-header', [
        a(href: '#', classes: 'brand', [
          img(
            src: '/images/grindvakt-guard-logo.jpg',
            attributes: {'alt': 'Grindvakt guard logo'},
          ),
          .text('Grindvakt'),
        ]),
        // Mobile toggle (hidden on desktop)
        Component.element(
          tag: 'button',
          classes: 'menu-toggle',
          attributes: {
            'id': 'menu-toggle',
            'aria-controls': 'site-nav',
            'aria-expanded': 'false',
          },
          children: [.text('Menu')],
        ),
        nav(id: 'site-nav', classes: 'nav', [
          a(href: '#install', [.text('Install')]),
          a(href: '#setup', [.text('Setup')]),
          a(href: '#security', [.text('Security')]),
          a(href: '#backgrounds', [.text('Backgrounds')]),
          a(href: 'https://docs.rs/grindvakt-core', [.text('Library')]),
          a(href: 'https://github.com/WeirdBrains/grindvakt/releases/latest', [
            .text('Releases'),
          ]),
        ]),
      ]),
      main_([
        section(id: 'hero', classes: 'hero', [
          div(classes: 'hero-inner', [
            div(classes: 'hero-left', [
              h1([.text('Your vigilant DNS guard')]),
              p([
                .text(
                  'Grindvakt keeps your DNS records pointing at your real public IPv4, '
                  'as many A and CNAME records as you like across DigitalOcean and DNSimple, '
                  'secured with an encrypted vault and a 24‑word recovery key. '
                  'Built in Rust. User-mode on Linux (systemd —user), macOS (launchd), '
                  'and Windows (manual-start service).',
                ),
              ]),
              div(classes: 'cta', [
                a(
                  href:
                      'https://github.com/WeirdBrains/grindvakt/releases/tag/v$appVersion',
                  classes: 'btn version',
                  [.text('v$appVersion')],
                ),
                a(
                  href: 'https://github.com/WeirdBrains/grindvakt/releases/latest',
                  classes: 'btn primary',
                  [.text('Download installers')],
                ),
                a(href: '#install', classes: 'btn', [
                  .text('Installation guide'),
                ]),
              ]),
            ]),
            div(classes: 'hero-right', [
              // Use the existing guard logo prominently as the hero ornament.
              img(
                src: '/images/grindvakt-guard-logo.jpg',
                classes: 'mjolnir',
                attributes: {'alt': '', 'aria-hidden': 'true'},
              ),
            ]),
          ]),
        ]),
        section(id: 'features', classes: 'features', [
          _feature(
            'Majority IP consensus',
            'Counts multiple sources and only accepts a strict majority. '
                'No ties. No first‑two shortcuts.',
          ),
          _feature(
            'Encrypted vault + recovery',
            'XChaCha20‑Poly1305 DEK, Argon2id password wrap, 24‑word recovery. '
                'Zero secrets on argv/env/logs.',
          ),
          _feature(
            'Many records, one setup',
            'New in 2.0: list any number of A and CNAME records in one config, across zones, '
                'with DigitalOcean and DNSimple side by side. One password, one schedule, '
                'and a summary of every record after each sync.',
          ),
          _feature(
            'DNSimple and DigitalOcean',
            'Create/update/no‑op A or CNAME records, with pagination and idempotency by default. '
                'Each zone is read once per run. Duplicate records are never guessed at.',
          ),
          _feature(
            'Errors that say what to do',
            'Every failure is a plain sentence: what could not be done, why, and the next step. '
                'Duplicate records are listed by id so you can delete the extra one.',
          ),
          _feature(
            'CNAME from a Weirdnet link',
            'Give a CNAME record a host name or a weirdnet-<app>://<name>/<path> '
                'link: the link\'s name becomes the CNAME target, re-read on every run.',
          ),
          _feature(
            'grindvakt-core library',
            'The same engine as a Rust crate for your own apps: A, AAAA and TXT records, '
                'IPv4/IPv6 discovery, plan/apply and the vault. Released in lockstep with the app.',
          ),
          _feature(
            'systemd —user',
            'Oneshot service + timer, explicit enrollment. No root, no auto‑enable.',
          ),
        ]),
        section(id: 'install', classes: 'install', [
          h2([.text('Install')]),
          p([
            .text(
              'Download an installer or the portable tarball from the v$appVersion GitHub release. '
              'The macOS package is for Apple Silicon Macs only; Intel Macs are not supported. '
              'The macOS package and Windows MSI are unsigned. They do not start a service, '
              'load a launch agent, or enroll credentials.',
            ),
          ]),
          ul(classes: 'downloads', [
            li([
              a(
                href:
                    'https://github.com/WeirdBrains/grindvakt/releases/download/v$appVersion/grindvakt-x86_64-musl.tar.gz',
                [.text('Linux x86_64 (musl, tar.gz)')],
              ),
            ]),
            li([
              a(
                href:
                    'https://github.com/WeirdBrains/grindvakt/releases/download/v$appVersion/grindvakt_${appVersion}_amd64.deb',
                [.text('Debian/Ubuntu (.deb)')],
              ),
            ]),
            li([
              a(
                href:
                    'https://github.com/WeirdBrains/grindvakt/releases/download/v$appVersion/grindvakt-$appVersion-1.x86_64.rpm',
                [.text('Fedora/RHEL (.rpm) — unsigned (use --nosignature)')],
              ),
            ]),
            li([
              a(
                href:
                    'https://github.com/WeirdBrains/grindvakt/releases/download/v$appVersion/grindvakt-$appVersion-1-x86_64.pkg.tar.zst',
                [.text('Arch Linux (.pkg.tar.zst)')],
              ),
            ]),
            li([
              a(
                href:
                    'https://github.com/WeirdBrains/grindvakt/releases/download/v$appVersion/grindvakt-$appVersion-macos-arm64.pkg',
                [.text('macOS Apple Silicon (.pkg) — unsigned, no Intel Macs')],
              ),
            ]),
            li([
              a(
                href:
                    'https://github.com/WeirdBrains/grindvakt/releases/download/v$appVersion/grindvakt-$appVersion-windows-x64.msi',
                [.text('Windows x64 (.msi) — unsigned, manual-start')],
              ),
            ]),
          ]),
          p([
            .text(
              'The Windows MSI registers the service and puts grindvakt on the PATH. In an elevated shell, run ',
            ),
            code([.text('grindvakt init')]),
            .text(', enroll with '),
            code([.text('grindvakt service enroll-credential')]),
            .text(', then start with '),
            code([.text('sc start Grindvakt')]),
            .text('. After the macOS package, install the LaunchAgent with '),
            code([.text('grindvakt service install')]),
            .text(' and load it later with launchctl. Linux setup is below.'),
          ]),
        ]),
        section(id: 'setup', classes: 'setup', [
          h2([.text('Setup (systemd —user)')]),
          ol([
            li([
              .text('Run '),
              code([.text('grindvakt init')]),
              .text(
                '. It asks for a default provider, zone, TTL and schedule, then for your records one at a time, '
                'then for an API token for each provider your records use. The settings land in ',
              ),
              code([.text('~/.grindvakt/config.toml')]),
              .text(':'),
              Component.element(
                tag: 'pre',
                children: [
                  Component.element(
                    tag: 'code',
                    children: [
                      .text('''config_version = 2
provider = "digitalocean"
zone = "example.com"
ttl = 300

[schedule]
interval_secs = 300

[[records]]
name = "home"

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
'''),
                    ],
                  ),
                ],
              ),
              p([
                .text('Add or remove records later with '),
                code([
                  .text('grindvakt record add www --target home.example.com'),
                ]),
                .text(' and '),
                code([.text('grindvakt record remove www')]),
                .text('. Then run:'),
              ]),
            ]),
            li([
              code([.text('grindvakt sync --dry-run')]),
            ]),
            li([
              code([.text('grindvakt service enroll-credential')]),
            ]),
            li([
              code([.text('grindvakt service install')]),
            ]),
            li([
              code([.text('systemctl --user enable --now grindvakt.timer')]),
            ]),
          ]),
          p([
            .text(
              'Enrollment is required before enabling the timer. Dry‑run reads your public IP and DNS state but does not write. '
              'One timer syncs every record; a sync ends with a summary like this:',
            ),
          ]),
          Component.element(
            tag: 'pre',
            children: [
              Component.element(
                tag: 'code',
                children: [
                  .text('''Public IPv4: 203.0.113.7

  RECORD            TYPE   NOW               AFTER             RESULT
  home.example.com  A      198.51.100.4      203.0.113.7       updated
  www.example.com   CNAME  home.example.com  home.example.com  no change
  site.example.net  CNAME  (none)            home.example.com  created

All 3 records are fine.
'''),
                ],
              ),
            ],
          ),
          p([
            .text(
              'The exit code is 0 when every record is fine, 1 when some need attention, and 2 when nothing could run. '
              'Upgrading from 1.x needs nothing: your old config keeps working, and the first command that edits it '
              'rewrites it in the new format and keeps the original as config.toml.v1.bak.',
            ),
          ]),
          h3([.text('Errors that say what to do')]),
          p([
            .text(
              'Every error reads as plain sentences: what Grindvakt could not do, why, and what to do next. '
              'If your provider holds more records than Grindvakt keeps at a name, that record is left unchanged '
              'and listed by id so you can delete the extra in the provider\'s DNS dashboard, then sync again; '
              'the other records still sync. Syncing never deletes records. Example:',
            ),
          ]),
          Component.element(
            tag: 'pre',
            children: [
              Component.element(
                tag: 'code',
                children: [
                  .text('''1 of 2 records are fine. 1 needs attention:

  www.example.com (A):
    DigitalOcean has 2 A records for www.example.com, but Grindvakt expects at most 1:
      - record id 111: 203.0.113.9 (ttl 300)
      - record id 112: 203.0.113.9 (ttl 300)
    Grindvakt will not choose one to overwrite, because it could replace the wrong record, so it changed nothing.
    To fix it, open the DigitalOcean DNS dashboard, delete the extra A records so only one remains, then run the sync again.
'''),
                ],
              ),
            ],
          ),
          h3([.text('CNAME records')]),
          p([
            .text('A record with '),
            code([.text('type = "cname"')]),
            .text(' takes exactly one of '),
            code([.text('target')]),
            .text(' (a host name) or '),
            code([.text('weirdnet_link')]),
            .text(
              ' (a Weirdnet resource link whose name becomes the target). '
              'Invitation links, user ids and IP addresses are refused, and a CNAME cannot be at the apex. '
              'A sync with only CNAME records makes no public IP lookup.',
            ),
          ]),
        ]),
        section(id: 'security', classes: 'security', [
          h2([.text('Security notes')]),
          ul([
            li([
              .text(
                'Strict majority for public IP; refuses ties with < 2 sources.',
              ),
            ]),
            li([.text('Vault file permissions validated; symlinks rejected.')]),
            li([
              .text(
                'Dry‑run never writes DNS. Tests cover pagination, duplicates, errors.',
              ),
            ]),
          ]),
        ]),
        section(id: 'backgrounds', classes: 'backgrounds', [
          h2([.text('Backgrounds')]),
          p([
            .text(
              'Download wallpapers featuring the Grindvakt guard logo in common desktop sizes. ',
            ),
          ]),
          div(classes: 'wallpaper-preview', [
            img(
              src: '/images/backgrounds/grindvakt-viking-preview.webp',
              attributes: {
                'alt': 'Grindvakt wallpaper preview',
                'loading': 'lazy',
              },
            ),
          ]),
          ul(classes: 'backgrounds-grid', [
            _bgCard('1920x1080'),
            _bgCard('2560x1440'),
            _bgCard('3840x2160'),
            _bgCard('1920x1200'),
            _bgCard('2560x1600'),
            _bgCard('3440x1440'),
          ]),
        ]),
      ]),
      footer(classes: 'site-footer', [
        .text('© '),
        .text('${DateTime.now().year} '),
        a(href: 'https://github.com/WeirdBrains/grindvakt', [
          .text('WeirdBrains / Grindvakt'),
        ]),
      ]),
      // External client-side script to toggle mobile menu.
      Component.element(
        tag: 'script',
        attributes: {'src': '/menu.js', 'defer': 'defer'},
      ),
    ]);
  }

  Component _feature(String title, String body) {
    return div(classes: 'feature', [
      h3([.text(title)]),
      p([.text(body)]),
    ]);
  }

  Component _bgCard(String size) {
    final href = '/images/backgrounds/grindvakt-viking-$size.png';
    final thumb = '/images/backgrounds/grindvakt-viking-$size-thumb.webp';
    final label = size == '3840x2160'
        ? '3840 × 2160 (4K, upscaled)'
        : size.replaceAll('x', ' × ');
    return li(classes: 'bg-card', [
      img(
        src: thumb,
        attributes: {
          'alt': 'Wallpaper $label',
          'loading': 'lazy',
          'width': '480',
        },
      ),
      div(classes: 'bg-caption', [
        span([.text(label)]),
        Component.element(
          tag: 'a',
          classes: 'download-link',
          attributes: {
            'href': href,
            'download': 'grindvakt-viking-$size.png',
            'aria-label': 'Download $label',
          },
          children: [.text('Download')],
        ),
      ]),
    ]);
  }
}
