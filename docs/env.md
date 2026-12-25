# Environment Variables

`make setup` copies the samples when the targets are missing:

| App | Sample | Target |
| --- | --- | --- |
| API | `apps/api/.env.sample` | `apps/api/.env.local` |
| Web | `apps/web/.env.example` | `apps/web/.env.local` |

Rust binaries read the process environment only. `scripts/with-env.sh <file> <command>` loads a file first (variables already set in the shell win), which is how `make dev`, `make migrate`, `make seed`, and the [Postgres tests](../CLAUDE.md#local-checks) use `apps/api/.env.local`.

Invalid or missing variables stop the process with a dotted key and every offending name, for example `api.config.env.invalid ENVIRONMENT, PORT`.

## API (`apps/api/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `local`, `development`, `staging`, or `production` |
| `HOST` | No | `127.0.0.1` | Bind address (`0.0.0.0` in containers) |
| `PORT` | No | `3000` | HTTP port |
| `LOG_LEVEL` | No | `info` | `debug`, `info`, `warn`, or `error` |
| `APP_URL` | No | `http://localhost:4000` | Where people open the web app. OAuth2 sends them back to `<APP_URL>/connections/callback` |
| `DATA_DIR` | No | `data` | Folder for Inkspace Storage (`files/<user id>`) and for changes that wait to be saved (`spool`) and encrypted files (`encrypted`). Back it up together with the database |
| `MAX_FILE_MB` | No | `100` | Largest file Inkspace stores or saves |
| `SECRET_KEY` | Yes | none | 32 random bytes in Base64 that seal the credentials of connected accounts. When it is lost, people connect their accounts again |
| `SOURCES_FILE` | No | none | TOML file with folders and servers ([sources](./sources.md)) |
| `CORS_ALLOWED_ORIGINS` | No | none | Comma-separated origins browsers may call from, each exactly as the browser sends it: scheme, host, and a port unless it is the default (`https://app.example.com`, `tauri://localhost`). No wildcards, paths, trailing slashes, or default ports (`:443` for `https`); an entry in another form stops the server at startup. `http://localhost` and `http://127.0.0.1` on any port are always allowed in `local` |
| `AUTO_MIGRATE` | No | `true` | Apply pending migrations before listening. `false` requires [manually applied migrations](./deployment-container.md#migrations) and only verifies their history |
| `DB_HOST` | Yes | none | Postgres host |
| `DB_PORT` | Yes | none | Postgres port |
| `DB_NAME` | Yes | none | Postgres database name |
| `DB_USER` | Yes | none | Postgres username |
| `DB_PASSWORD` | Yes | none | Postgres password (inject from your secret store outside `local`) |
| `DB_SSL` | No | off for `local`, on elsewhere | `true` or `false`; overrides the default |
| `DB_SSL_ROOT_CERT` | No | bundled Mozilla roots | PEM file with the CA that signed the server certificate (for example a cloud provider bundle) |
| `DB_READONLY_USER` | No | none | Set to `readonly` for `make migrate` or `server migrate` to manage the role |
| `DB_READONLY_PASSWORD` | No | none | Set together with `DB_READONLY_USER`. Omit both to skip role management |

With SSL on, connections use `verify-full`: the certificate must chain to a trusted root and match `DB_HOST`.

## Migrate and Seed Binaries

The local `migrate` binary and `server migrate` apply migrations even when `AUTO_MIGRATE=false`. Only these manual commands use the optional `DB_READONLY_*` pair. Avoid passing those credentials to the running API.

The manual commands and `seed` use the database connection settings above. Only `seed` reads `SEED_*` variables.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `seed` refuses to run in `production` |
| `LOG_LEVEL` | No | `info` | Log level |
| `SEED_DIR` | No | `packages/database/seed` | Root folder that holds seed folders |
| `SEED_SKIP_IF_POPULATED` | No | none | `1` enables `SEED_SKIP_QUERY` |
| `SEED_SKIP_QUERY` | No | none | SQL returning one boolean; `true` skips seed |

## Editor

Without `EDITOR_URL` documents can be stored, listed and downloaded but not opened.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `EDITOR_URL` | No | none | Where Inkspace reaches the document server ([ADR-007](./adr/007-editor-and-clients.md)) |
| `EDITOR_PUBLIC_URL` | No | `EDITOR_URL` | Where browsers reach it |
| `WOPI_PORT` | No | `3001` | Port of the endpoints for the document server, on `HOST` |
| `WOPI_URL` | No | `http://localhost:<WOPI_PORT>` | Where the document server reaches that port |

### Encrypted Documents

The document server cannot read encrypted documents. They open in an [editor that runs in the browser](./adr/010-browser-editor.md).

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `BROWSER_EDITOR_DIR` | No | none | Folder that `scripts/install-browser-editor.sh` filled. Without it encrypted documents can only be downloaded |
| `BROWSER_EDITOR_PORT` | No | `3002` | Port of the editor, on `HOST` |
| `BROWSER_EDITOR_URL` | No | `http://localhost:<BROWSER_EDITOR_PORT>` | Where browsers reach that port. Must be another origin than `APP_URL`, without a path |

## Assistant

Without `AI_URL` the web app shows no assistant. The model gets excerpts of people's documents ([ADR-011](./adr/011-search-and-assistant.md#assistant)).

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `AI_URL` | No | none | Server with the chat completions API, up to the part before `/chat/completions` (`http://localhost:11434/v1` for Ollama) |
| `AI_MODEL` | With `AI_URL` | none | Name of the model on that server |
| `AI_API_KEY` | No | none | Key for that server |

## Authentication

RSAuth reads its settings from `AUTH_*` variables; its [reference](https://github.com/atb00ker/rsauth/blob/main/docs/reference.md) lists them all. These matter from the start:

| Variable | Required | Description |
| --- | --- | --- |
| `AUTH_PUBLIC_URL` | Yes | Where browsers and apps reach this API, without a path: the same address as [`PUBLIC_API_URL`](#web-appswebenvlocal) of the web app. A sign-in is made for one address, so nobody can sign in at another one. Needs `https`, except for loopback addresses such as `http://localhost:3000` |
| `AUTH_SETUP_TOKEN` | For the first account | Whoever registers first must know it and becomes the administrator. The sample's value is refused outside `local` |
| `AUTH_OPAQUE_SETUP` | Yes | Secret of the password protocol. Losing or changing it locks every password account out |
| `AUTH_ENCRYPTION_KEY` | Yes | Seals display names in the database |
| `AUTH_VAULT` | No | `true` lets people turn on [end-to-end encryption](./adr/009-end-to-end-encryption.md) of Inkspace Storage. Do not turn it off again while accounts use it, because they could not unlock their files |

The server does not start with an `AUTH_*` variable that does nothing, for example one of a sign-in method that is off.

`server setup <env file>` adds `AUTH_OPAQUE_SETUP`, `AUTH_ENCRYPTION_KEY` and `SECRET_KEY` to an env file when they are missing and leaves existing values alone. `make setup` runs it.

Public routes (no session required): `/health`, `/health/ready` and the sign-in routes under `/api/auth`. In `local`, `/doc` and `/ui` are open too; elsewhere they do not exist ([OpenAPI](./openapi.md)).

## Web (`apps/web/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `PUBLIC_API_URL` | No | `http://localhost:3000` | Base URL for API requests from the browser (inlined at build time). The same address as `AUTH_PUBLIC_URL` of the API |
