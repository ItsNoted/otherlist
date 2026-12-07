# Otherlist

**A place for every list.**

Otherlist is a self-hosted publishing platform for curated lists and articles. Publish alternatives to popular products or share recommendations about any subject. Every published collection has its own page and shareable URL.

> [!NOTE]
> Otherlist is in early development. The administrator workflow is intended for trusted private-network evaluation, not a production public deployment.

## Collection types

| Type | Example |
| --- | --- |
| Standard | Books Worth Reading Twice |
| Alternatives | Beyond Google Photos |

Each entry has a name, with optional URL and notes. Collections have a title, description, optional article text and a cover.

## Features

- Magazine-style 16:9 grid cards and compact list view.
- Public collection pages with search and type filters.
- Six editable example collections seeded once in PostgreSQL.
- Administrator login with Argon2id passwords and expiring server-side sessions.
- Collection editor with plain-text articles, draft and publishing controls.
- Browser-local guest bookmarks and PostgreSQL-backed signed-in bookmarks.
- Light and dark themes with a moon/sun toggle.
- Responsive layouts and Tabler-based SVG icons.

## Self-hosting

The application and PostgreSQL run as separate containers. The database is not exposed on a host port. For a new deployment, clone the repository and set credentials in a local `.env` file:

```dotenv
OTHERLIST_DB_PASSWORD=replace-with-a-strong-random-database-password
OTHERLIST_INITIAL_PASSWORD=replace-with-a-strong-initial-password
OTHERLIST_HOST_IP=127.0.0.1
OTHERLIST_HOST_PORT=8095
OTHERLIST_SECURE_COOKIES=0
```

The initial administrator is `otherlist`. If no initial password is specified, the temporary password is `otherlist` and must be changed on first login. All replacement passwords require at least 10 characters. Set a unique initial password before exposing the service. Set `OTHERLIST_SECURE_COOKIES=1` behind an HTTPS reverse proxy. Use a trusted network during development.

### Prebuilt image (Linux amd64)

After the matching image is published:

```bash
git clone https://github.com/ItsNoted/otherlist.git
cd otherlist
docker compose -f compose.image.yaml pull
docker compose -f compose.image.yaml up -d --no-build
```

Open `http://<server-ip>:8095/login`. Change the initial password, then visit `/admin`.

For updates:

```bash
git pull --ff-only
docker compose -f compose.image.yaml pull
docker compose -f compose.image.yaml up -d --no-build
```

PostgreSQL uses the named volume `otherlist-postgres`. Existing SQLite preview volumes are not migrated or deleted; they contained no editable collections. Do not remove volumes to update. The first PostgreSQL start seeds the six examples. A deleted example will not reappear on restart.

### Rapid design preview

Mount frontend files from the checkout:

```bash
docker compose -f compose.image.yaml -f compose.preview.yaml up -d --no-build
```

After this one-time setup, edit or pull the HTML templates, CSS and JavaScript and refresh the browser. Runtime MiniJinja templates do not require Rust compilation. Backend changes still require an updated image.

### Build from source

```bash
docker compose up -d --build
```

## Technology stack

| Component | Technology |
| --- | --- |
| Backend | Rust / Axum / Tokio |
| Database | PostgreSQL / SQLx |
| Templates | MiniJinja at runtime |
| Frontend | HTML, CSS and vanilla JavaScript |
| Authentication | Argon2id and server-side sessions |
| Deployment | Docker Compose / GHCR |

## Development roadmap

- [x] Rust application foundation
- [x] Editorial grid and list views
- [x] Initial PostgreSQL schema and seeded collections
- [x] Administrator login and first-password change
- [x] Collection editor and publishing workflow
- [x] Database-backed signed-in bookmarks
- [ ] Rich-text editor and image uploads
- [ ] Public user registration and account management
- [ ] Categories, tags and expanded search
- [ ] Administration and moderation tools
- [ ] Import and export
- [ ] Production security review and first release
- [ ] Voting (later release)

## Native development

Start a local PostgreSQL instance and set `DATABASE_URL` to its connection URL. Run `cargo run` with a current stable Rust toolchain. The default bind address is `127.0.0.1:8080`.

Run `cargo test --locked` against a dedicated PostgreSQL test instance with a role permitted to create test databases. The tests create isolated databases.

## Contributing

Suggestions and feedback are welcome through [GitHub Issues](https://github.com/ItsNoted/otherlist/issues).

## License

Otherlist is released under the [MIT License](LICENSE). See [icon attribution](NOTICE-icons.md).
