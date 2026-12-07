# Otherlist

**A place for every list.**

Otherlist is a self-hosted publishing platform for curated lists and articles. Publish alternatives to popular products, share recommendations about any subject or write an article around a collection.

Unlike a traditional blog, each list has structured entries of its own. A collection can stand alone or include an article that explains the recommendations. Every published collection has a dedicated page and a shareable URL.

> [!NOTE]
> Otherlist is in early development. A working interface preview is available from this repository. Publishing tools, accounts and PostgreSQL support are still under development.

## Two kinds of lists

| Type | Purpose | Example |
| --- | --- | --- |
| Standard | Curate recommendations or resources about any subject | Books Worth Reading Twice |
| Alternatives | Recommend replacements for a product, service or activity | Beyond Google Photos |

Each entry requires a title. Links, descriptions and images are optional. Collections can contain plain-text entries, linked resources or a mixture of both.

## Collection publishing

The planned editor will allow authors to add a collection title, short description and optional article content. A featured image can accompany each collection, and entries can be reordered without rewriting the article.

Otherlist is designed for public discovery, with dedicated collection pages and readable URLs. It is not a task manager or a personal productivity suite.

## Features

### Available in the development preview

- Magazine-style grid view with 16:9 covers.
- Compact list view with inline entry previews.
- Six example collections with individual article pages.
- Search and filters for both list types.
- Browser-local bookmarks and a saved collections view.
- Light and dark themes with a moon/sun toggle.
- Remembered theme and layout preferences.
- Responsive layouts with inline SVG icons based on Tabler Icons.

### Planned

- Collection creation and editing with an article editor.
- Drafts and publishing controls.
- Featured image uploads and optional entry images.
- Drag-and-drop entry ordering.
- PostgreSQL storage for collections and articles.
- Local accounts with authentication.
- Account-based bookmarks.
- Categories, tags and search across collection entries.
- Administration and content moderation.
- Import and export of collections.

Voting is planned for a later release.

## Self-hosting

Otherlist is designed to run with Docker Compose. The intended production database is PostgreSQL, which will replace the SQLite database used by the current development preview.

No paid APIs or AI services are required.

### Docker Compose (prebuilt image)

CI publishes Linux amd64 images to GitHub Container Registry after validation. Once the first package is published and its visibility is set to public, pull the finished image instead of compiling Rust locally.

For an existing checkout (or after cloning the repository):

```bash
git pull --ff-only
docker compose -f compose.image.yaml pull
docker compose -f compose.image.yaml up -d --no-build
```

Use the same checkout directory to preserve the existing Compose project and named data volume. Repeat these commands for updates. To pin a version, set `OTHERLIST_IMAGE` to a published `sha-<commit>` tag.

For rapid CSS, JavaScript and cover image previews, mount the checkout's assets into the prebuilt container:

```bash
docker compose -f compose.image.yaml -f compose.preview.yaml up -d --no-build
```

With that override active, edit assets in the checkout and refresh the browser. HTML templates and Rust code still require a new image. The prebuilt image targets Linux amd64; other architectures can build from source.

### Docker Compose (build from source)

Build the current preview from source:

```bash
git clone https://github.com/ItsNoted/otherlist.git
cd otherlist
docker compose up -d --build
```

Open `http://<server-ip>:8095` in your browser.

The current repository includes this Compose configuration:

```yaml
services:
  otherlist:
    build: .
    ports:
      - "${OTHERLIST_HOST_IP:-0.0.0.0}:${OTHERLIST_HOST_PORT:-8095}:8080"
    volumes:
      - otherlist-data:/data
    restart: unless-stopped
volumes:
  otherlist-data:
```

The named volume preserves the preview's SQLite database across container rebuilds. The six example collections are bundled with the application rather than stored in the database.

To update:

```bash
git pull --ff-only
docker compose up -d --build
```

The host IP and port can be configured in a local `.env` file:

```dotenv
OTHERLIST_HOST_IP=0.0.0.0
OTHERLIST_HOST_PORT=8095
```

> [!IMPORTANT]
> Keep the development preview on a trusted private network until authentication is implemented. Set `OTHERLIST_HOST_IP=127.0.0.1` for local-only access. The first prebuilt package must finish publishing and be made public before anonymous pulls will work.

## Technology stack

| Component | Technology |
| --- | --- |
| Backend | Rust |
| Web framework | Axum |
| Async runtime | Tokio |
| Database | PostgreSQL (planned; preview currently uses SQLite) |
| Database access | SQLx |
| HTML templates | Askama |
| Frontend | HTML and CSS with vanilla JavaScript |
| Icons | Tabler-based inline SVG |
| Password hashing | Argon2id (planned) |
| Deployment | Docker Compose |

## Development roadmap

- [x] Initial Rust application foundation
- [x] Editorial grid and list views
- [x] Example collections and dedicated article pages
- [x] Light and dark themes
- [x] Initial automated tests and container builds
- [ ] PostgreSQL migration
- [ ] Local accounts and authentication
- [ ] Collection and article editor
- [ ] Image uploads and publishing workflow
- [ ] Database-backed public discovery and search
- [ ] Account-based bookmarks
- [ ] Administration and moderation
- [ ] Import and export
- [ ] Production validation and first release
- [ ] Voting (later release)

## Native development

Run `cargo run` with a current stable Rust toolchain and open `http://localhost:8080`.

Set `OTHERLIST_DATA_DIR` to override the preview data directory (default `data`) or `OTHERLIST_BIND` to override the listen address (default `127.0.0.1:8080`). The container listens on internal port 8080 and persists data in `/data`.

Run `cargo test --locked` to check the schema and HTTP routes.

## Contributing

Suggestions and feedback are welcome through [GitHub Issues](https://github.com/ItsNoted/otherlist/issues).

## License

Otherlist is released under the [MIT License](LICENSE). See [icon attribution](NOTICE-icons.md) for third-party icon credits.
