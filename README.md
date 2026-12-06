# Otherlist

**A place for every list.**

Otherlist is a self-hosted application for creating and sharing lists about anything. Keep track of everyday tasks, collect useful links or publish your own recommendations for others to discover.

Your lists can be personal or shared with the community. Every published list has its own page and shareable URL.

> [!NOTE]
> Otherlist is in early development. The features below are planned. Installable releases and container images are not yet available.

## List types

| Type | Example |
| --- | --- |
| Standard list | Favorite books or movies |
| Link collection | Useful websites and online resources |
| Alternatives list | Replacements for software or services |
| Ranked list | Top 10 video games |
| Tier list | Rank games or albums using custom tiers |
| To-do list | Weekend projects and daily tasks |
| Checklist | Vacation packing |
| Shopping list | Weekly groceries |
| Wishlist | Future purchases and gift ideas |

Lists can contain text, with optional links and notes. Additional fields will be available where appropriate.

## Planned features

### Creating lists

- Create lists about any subject.
- Add descriptions and optional images to individual entries.
- Retrieve website titles and favicons when adding links.
- Reorder entries using drag-and-drop.
- Organize longer lists into sections.
- Create custom tiers with configurable names and colors.
- Move items between tiers and export rankings as PNG images.
- Track task completion and progress.
- Add optional due dates to tasks.
- Track quantities or prices in shopping lists and wishlists.
- Duplicate existing lists for reuse.
- Import and export lists using portable formats.

### Sharing and discovery

- Publish lists with a unique shareable URL.
- Keep lists private or share them through unlisted links.
- Browse public lists and search by subject.
- Organize collections using categories and tags.
- Save lists created by other members.
- Like public lists and clone them into your own account.
- Invite other members to collaborate.
- Embed public lists on other websites.

### Personal workspace

- Manage your lists from a personal dashboard.
- Pin frequently used lists.
- Archive lists without deleting them.
- Maintain a profile featuring your published lists.
- Choose between light and dark themes.
- Use the application on desktop or mobile.

## Self-hosting

Otherlist is designed to run in a single Docker container with SQLite for persistent storage. A separate database server will not be required.

The application will support private installations with registration controls. Public instances will have moderation tools for managing members and reported content.

Otherlist will not depend on paid APIs or AI services. Installation instructions and backup procedures will be documented with the first runnable release.

## Technology stack

| Component | Planned technology |
| --- | --- |
| Backend | Rust |
| Web framework | Axum |
| Async runtime | Tokio |
| Database | SQLite |
| Database access | SQLx |
| HTML templates | Askama |
| Frontend | HTML and CSS with vanilla JavaScript |
| Password hashing | Argon2id |
| Deployment | Docker Compose |

## Development roadmap

- [ ] Application foundation and database migrations
- [ ] Local accounts and authentication
- [ ] Personal dashboard and list editor
- [ ] Standard lists and link collections
- [ ] To-do lists and checklists
- [ ] Ranked lists and tier lists
- [ ] Shopping lists and wishlists
- [ ] Publishing and visibility controls
- [ ] Public discovery and search
- [ ] User profiles and community features
- [ ] Collaborative editing
- [ ] Import and export
- [ ] Administration and moderation
- [ ] Automated testing and container builds
- [ ] Installation documentation and first release

The first release will establish the list editor and sharing experience. Additional list formats and community features will follow as the application matures.

## Contributing

Suggestions and feedback are welcome through [GitHub Issues](https://github.com/ItsNoted/otherlist/issues). Development instructions will be added as the application takes shape.

## License

Otherlist is released under the [MIT License](LICENSE).

## Development preview

For Docker, run `docker compose up -d --build` and open `http://<server-ip>:8095` from another device on your network. The default host binding is `0.0.0.0`. Set `OTHERLIST_HOST_IP=127.0.0.1` for local-only access or `OTHERLIST_HOST_PORT` to use a different host port. These Compose variables can be set in a local `.env` file.

For native development, run `cargo run` with a current stable Rust toolchain and open `http://localhost:8080`. This preview includes the application shell, theme switching and database initialization. Accounts and list editing are not implemented yet.

Set `OTHERLIST_DATA_DIR` to override the data directory (default `data`) or `OTHERLIST_BIND` to override the listen address (default `127.0.0.1:8080`). The container listens on internal port 8080 and persists data in `/data`.

Run `cargo test` to check the schema and HTTP routes.
