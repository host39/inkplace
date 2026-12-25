<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<img src="docs/brand/logo/svg/inkspace-icon.svg" width="88" height="88" alt="" />

# Inkspace

<a href="https://github.com/host39/inkspace/actions/workflows/code-quality.yml"><img src="https://github.com/host39/inkspace/actions/workflows/code-quality.yml/badge.svg" alt="CI"></a>
<a href="LICENSE"><img src="https://img.shields.io/badge/license-PolyForm%20Noncommercial-2443A6" alt="License: PolyForm Noncommercial"></a>

</div>

One place to find, open and edit your documents, spreadsheets and presentations, on your own server. Files stay where they are: on the server, in Nextcloud or in OxiCloud. Inkspace lists them together, opens them in an editor in the browser, and saves back to the same file.

- **Every source in one list**, with the place each document lives in. A source that is down does not hide the others.
- **Paste a link** from Nextcloud or OxiCloud to open its document.
- **Saves never overwrite work you have not seen.** Conflicts are yours to decide, and changes survive a server that is down.
- **Encrypt your own files** so that only you can read them, and still edit them in the browser.
- **Bring your editor**: any document server that speaks WOPI. Tested with Euro-Office.

The web app runs in any current browser, on phones too. There are apps for [Linux](./apps/dca/README.md) and [Android](./apps/apk/README.md), which also accept a self-signed certificate once you trust it. Everything it does is also in the [API](./docs/openapi.md).

Started from [Rust Initialization](https://github.com/atb00ker/template-rust-init).

---

## Prerequisites

- Rust stable (see `rust-toolchain.toml`; rustup installs it on first build)
- Node.js 22 (see `.nvmrc`) and pnpm 10
- Docker (for the local Postgres database)
- Make (optional, recommended)
- The WebAssembly target and `wasm-bindgen` (`make tools`)
- Optional: [`watchexec`](https://github.com/watchexec/watchexec) (`cargo install --locked watchexec-cli`) to restart the API on change

---

## Quick Start

```bash
make tools          # once: the compiler target and command for WebAssembly
make setup          # install, copy .env.local files, start Postgres, migrate + seed
make dev            # Postgres, API on :3000 + web on :4000
```

The API applies pending PostgreSQL migrations before listening. For manual deployment, see [migration settings](./docs/deployment-container.md#migrations).

Open <http://localhost:4000>. The first visit asks for the setup token (`AUTH_SETUP_TOKEN` in `apps/api/.env.local`) and creates the administrator. Opening documents needs a [document server](./docs/deployment-container.md#document-server), and opening encrypted ones the [browser editor](./docs/deployment-container.md#encrypted-documents). In `local`, the OpenAPI document is at <http://localhost:3000/doc> and Swagger UI at <http://localhost:3000/ui>.

For a single app:

```bash
make dev-api        # starts Postgres, API only on :3000
make dev-web        # web only on :4000
```

---

## Make Commands

| Command | Description |
| --- | --- |
| `make install` | Install pnpm and Cargo dependencies |
| `make update` | Update dependencies within semver ranges |
| `make update-latest` | Update pnpm dependencies to latest stable; bump Cargo versions in `Cargo.toml` by hand |
| `make setup` | Install, copy env, start DB, migrate, seed |
| `make dev` | Start Postgres, then run API + web in parallel |
| `make dev-api` | Start Postgres, then run the API only |
| `make dev-web` | Run the web dev server only |
| `make migrate` | Apply migrations and optional readonly grants |
| `make seed` | Apply local SQL seed files |
| `make migrations` | Scaffold a migration pair (`name=create_widgets`) |
| `make tools` | Install the wasm32 target and the `wasm-bindgen` command |
| `make wasm` | Build the encryption of the web app to WebAssembly |
| `make contracts` | Regenerate TypeScript bindings from the Rust contracts |
| `pnpm db:stop` / `pnpm db:reset` | Stop or reset the Postgres container |
| `make test` | Rust and TypeScript unit tests |
| `make check` | Format, lint, type-check, run unit tests, and check dependency boundaries |
| `make audit` | Dependency advisories, licenses, and sources by `deny.toml`, plus `pnpm audit --prod` (needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and the network; the Security workflow runs the same) |
| `make build` | Release binaries + production web bundle |
| `make desktop` / `make apk` | Package the [Linux](./apps/dca/README.md#build) or the [Android](./apps/apk/README.md#build) app |
| `make native-check` | Format check, Clippy and tests of both apps (needs WebKitGTK) |
| `make clean` | Wipe build output, dependencies, and the database volume |

Use `make help` to list targets available in this checkout.

After `make update` or `make update-latest`, run `make check` to catch breaking changes. New versions do not wait before `1.0.0`; [dependency updates](./docs/dependency-updates.md) says how the wait comes back.

See [local checks](CLAUDE.md#local-checks) for Postgres and Bruno integration tests.

---

## Package Map

| Path | Package | Responsibility |
| --- | --- | --- |
| `apps/api` | `inkspace-api` | axum HTTP server, composition root, OpenAPI routes, WOPI endpoints, `migrate` and `setup` commands |
| `apps/web` | `@inkspace/web` | Rsbuild and React Router SPA |
| `apps/dca` | `inkspace-dca` | Linux app |
| `apps/apk` | `inkspace-apk` | Android app |
| `packages/native` | `inkspace-native` + `@inkspace/native` | What both apps share: the window, the choice of the server, trusted certificates |
| `packages/core` | `inkspace-core` | Domain entities, services, ports, shared errors and types |
| `packages/cloud` | `inkspace-cloud` | Nextcloud and OxiCloud accounts as sources |
| `packages/text` | `inkspace-text` | The text of documents, for the search |
| `packages/assistant` | `inkspace-assistant` | The language model behind the assistant |
| `packages/editor` | `inkspace-editor` | The document server: pages per file type and its signatures |
| `packages/security` | `inkspace-security` | Sealed credentials and the HTTP client for other servers |
| `packages/storage` | `inkspace-storage` | Inkspace Storage, folders of the server, changes that wait to be saved |
| `packages/vault` | `inkspace-vault` | End-to-end encryption for the web app, as WebAssembly |
| `packages/database` | `inkspace-database` | Postgres pool, env, migrations, seed, sqlx repositories |
| `packages/middleware` | `inkspace-middleware` | CORS, error handler, request id, request logger |
| `packages/logger` | `inkspace-logger` | tracing subscriber (readable locally, JSON elsewhere) |
| `packages/contracts` | `inkspace-contracts` + `@inkspace/contracts` | Shared DTOs: OpenAPI schemas, TypeScript bindings, Zod schemas |

---

## Environment Variables

See [docs/env.md](./docs/env.md) for the full reference. `make setup` copies `apps/api/.env.sample` to `apps/api/.env.local` and `apps/web/.env.example` to `apps/web/.env.local`.

---

## Documentation

- **Architecture**: [docs/adr/001-domain-driven-design.md](./docs/adr/001-domain-driven-design.md) (layering, dependency rules, adding a domain end to end)
- **Rust backend stack**: [docs/adr/003-rust-backend-stack.md](./docs/adr/003-rust-backend-stack.md)
- **Contracts shared with the web app**: [docs/adr/004-contracts-and-type-sharing.md](./docs/adr/004-contracts-and-type-sharing.md)
- **Migrations and seed**: [docs/adr/002-database-migrations-and-seed.md](./docs/adr/002-database-migrations-and-seed.md)
- **Authentication**: [docs/adr/005-authentication-with-rsauth.md](./docs/adr/005-authentication-with-rsauth.md) (use rsauth, never hand-rolled auth)
- **Sources**: [docs/sources.md](./docs/sources.md) (folders, Nextcloud and OxiCloud)
- **Editing and saving**: [docs/adr/008-document-hub-and-saving.md](./docs/adr/008-document-hub-and-saving.md)
- **Editor and clients**: [docs/adr/007-editor-and-clients.md](./docs/adr/007-editor-and-clients.md)
- **End-to-end encryption**: [docs/adr/009-end-to-end-encryption.md](./docs/adr/009-end-to-end-encryption.md)
- **Browser editor for encrypted documents**: [docs/adr/010-browser-editor.md](./docs/adr/010-browser-editor.md)
- **Linux and Android apps**: [docs/adr/012-linux-and-android-apps.md](./docs/adr/012-linux-and-android-apps.md)
- **Environment variables**: [docs/env.md](./docs/env.md)
- **Data on the server**: [docs/server-data.md](./docs/server-data.md) (every stored field, and what encryption covers)
- **OpenAPI / Swagger**: [docs/openapi.md](./docs/openapi.md)
- [Deploy the API container](./docs/deployment-container.md) with PostgreSQL and a reverse proxy for TLS
- **Shared conventions** (what flows from this template to other repos, and how): [docs/template/README.md](https://github.com/atb00ker/template-rust-init/blob/main/docs/template/README.md)
- [Agent instructions](./CLAUDE.md) for local commands, hooks, path rules and the shared DotMCP working agreement

---

## License

[PolyForm Noncommercial License 1.0.0](./LICENSE). Noncommercial use, changes, and redistribution are allowed as long as the license terms and the `Required Notice` line travel with the code. Commercial use needs a separate license from the copyright holder.

The Inkspace™ name and logo are trademarks of this project and are not covered by the license. See [TRADEMARKS.md](TRADEMARKS.md) before using them anywhere else.
