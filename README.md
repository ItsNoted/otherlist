# Otherlist

Self-hosted polls and surveys with shareable links, embeddable forms and private response management.

Otherlist is free and open source software. It runs on your own infrastructure, without paid APIs or external analytics.

> **Development preview:** Otherlist is being reworked into a polling and survey platform. The previous Rust collection prototype is preserved in Git history. Do not expose an unconfigured instance publicly.

## Features

| Feature | Polls | Surveys |
| --- | :---: | :---: |
| Single choice | ✓ | ✓ |
| Multiple choice | ✓ | ✓ |
| Written responses | | ✓ |
| Ratings (1–5) | | ✓ |
| Multiple questions | | ✓ |
| Anonymous responses | ✓ | ✓ |
| Shareable public link | ✓ | ✓ |
| HTML iframe embed | ✓ | ✓ |
| Scheduled closing | ✓ | ✓ |
| Results visibility controls | ✓ | ✓ |
| CSV export | ✓ | ✓ |

The visual builder supports adding, removing and reordering questions. Published links remain stable, and question definitions cannot change after responses are collected.

## Quick start

Requires Docker and Docker Compose.

```sh
git clone https://github.com/ItsNoted/otherlist.git
cd otherlist
cp .env.example .env
docker compose -f compose.image.yaml pull
docker compose -f compose.image.yaml up -d --no-build
```

Open `http://YOUR-SERVER-IP:8095/admin/`.

The initial administrator is `otherlist` with temporary password `otherlist` unless overridden in `.env`. The first login requires a new password of at least 10 characters.

Before public deployment, set a unique initial password and database password, use HTTPS, configure `OTHERLIST_PUBLIC_URL` and enable `OTHERLIST_SECURE_COOKIES=1`. Only the application port is exposed. PostgreSQL stays on the internal Docker network.

### Updating

```sh
git pull --ff-only
docker compose -f compose.image.yaml pull
docker compose -f compose.image.yaml up -d --no-build
```

Forms and responses are stored in the `otherlist-forms-postgres` volume. The old Rust prototype database uses a different volume and is not modified or migrated.

### Embedding

Create a form, set its status to **Open**, then open **Share & embed**.

```html
<iframe
  src="https://polls.example.com/embed/example-poll"
  title="Example poll"
  width="100%"
  height="520"
  loading="lazy"
  style="border:0"
></iframe>
```

Use an HTML block in a blog or website editor. Adjust the height for longer surveys. Public pages and embeds use the same responses. The embed does not require third-party cookies. Public results contain aggregate counts, not written answers.

### Local form protection

Every new and existing form enables three independent protections by default: ALTCHA v1-compatible proof of work, one response per connecting IP, and a hidden honeypot field. The builder lets administrators toggle each one. The proof-of-work solver runs in a local browser worker using bundled MIT-licensed js-sha256 (v0.11.1), including plain HTTP on a private LAN. It does not contact ALTCHA servers or require API keys. It is not the official ALTCHA widget. No anonymous poll can guarantee one vote per person; these controls do not provide upstream DDoS protection.

### Duplicate responses

Optional duplicate protection uses a per-form keyed hash of the connecting IP address; raw IPs are not stored by the application. It is not a guarantee of one vote per person. Shared networks and reverse proxies may appear as a single address. Disable the option for these deployments until trusted-proxy configuration is available. Reverse proxy access logs are separate from the application's database.

## Development

Otherlist uses the **PFPJ** stack.

| Component | Technology |
| --- | --- |
| Application | Python 3.12 |
| Web framework | Flask |
| Database | PostgreSQL |
| Templates | Jinja2 |
| Database driver | Psycopg 3 |
| Server | Gunicorn |
| Frontend | HTML, CSS and JavaScript |

For local development, build once and mount the source files:

```sh
docker compose -f compose.yaml -f compose.preview.yaml up -d --build
```

Afterward, templates and static assets update with a browser refresh. Python changes reload the development worker automatically. Rebuild only when dependencies or the Dockerfile change. Restart after database migrations to initialize the new schema.

Run tests against a dedicated PostgreSQL test database:

```sh
python -m venv .venv
. .venv/bin/activate
pip install -r requirements-dev.txt
export OTHERLIST_TEST_DATABASE_URL=postgresql://user:password@localhost/test_db
pytest
```

Integration tests create and remove isolated schemas. CI runs tests before building the container and publishes the exact image that passed smoke tests, without rebuilding it.

## Project structure

```text
otherlist/
  __init__.py       Application factory
  admin.py          Form management and exports
  auth.py           Administrator authentication
  db.py             PostgreSQL and migrations
  forms.py          Validation and aggregation
  public.py         Public forms, embeds and results
  static/           CSS and JavaScript
  templates/        Jinja2 templates
migrations/         Versioned SQL
tests/              Unit and integration tests
.github/workflows/  CI and image publishing
```

## Roadmap

- [x] Poll and survey builder
- [x] Standalone links and iframe embeds
- [x] Response management and CSV export
- [x] Draft, open and closed states
- [ ] Custom branding and embed themes
- [ ] Password-protected forms
- [ ] Configurable trusted proxies
- [ ] Public launch security review

## License

[MIT](LICENSE)
