# Container Deployment

The [API image](../apps/api/Dockerfile) runs a static Rust server as UID and GID `10001`. The `scratch` image contains only `/server` and a CA bundle. It needs PostgreSQL, a volume for `/data`, and an external reverse proxy for HTTPS. Editing also needs a [document server](#document-server). Serve the web bundle separately.

## Build and Run

Build from the repository root after reviewing the embedded SQL in `packages/database/migrations/`.

```bash
docker build -f apps/api/Dockerfile -t inkspace-api .
```

Create the PostgreSQL database first. Store the [API environment](./env.md) outside the repository, for example in a protected `/etc/inkspace/api.env` file. Set `ENVIRONMENT=production`, `APP_URL` and `AUTH_PUBLIC_URL`, supply `DB_HOST`, `DB_PORT`, `DB_NAME`, `DB_USER` and `DB_PASSWORD`. Then add the secrets once with `docker run --rm --user 0 -v /etc/inkspace:/etc/inkspace inkspace-api setup /etc/inkspace/api.env`. `AUTH_PUBLIC_URL` is the public address of the API, such as `https://api.example.com`, and never an internal one. Use a database hostname reachable from the container. PostgreSQL TLS verification defaults to on in production. For a private CA, mount its certificate read-only and set `DB_SSL_ROOT_CERT` to the path inside the container.

For a reverse proxy running on the host, publish the HTTP port on loopback.

```bash
docker run -d --name inkspace-api --read-only \
  --env-file /etc/inkspace/api.env \
  -v inkspace-data:/data \
  -p 127.0.0.1:3000:3000 inkspace-api
curl --fail http://127.0.0.1:3000/health/ready
```

Run the probe once the server logs `api.server.listening`. Terminate TLS at the proxy and forward requests to `http://127.0.0.1:3000`. For a proxy in Docker, use a shared private network and forward to `http://inkspace-api:3000` without publishing the port. Keep the API off the public network.

The server closes a connection that has not sent its request headers within 10 seconds, holds at most 1,024 connections at once (more wait to be accepted), and answers `408` with `REQUEST_TIMEOUT` when a request, including reading its body, takes longer than 30 seconds. Uploads, downloads and the WOPI endpoints have no such limit; an upload ends when its client sends nothing for a minute, and it stores nothing when its session ended meanwhile (`Limits` in `apps/api/src/helpers/serve.rs`, `REQUEST_TIMEOUT` in `packages/middleware/src/deadline.rs`). The proxy must allow bodies of `MAX_FILE_MB`, and its own timeouts should not be shorter.

Run one container per database and data volume ([why](./adr/008-document-hub-and-saving.md#consequences)).

## Document Server

Run [Euro-Office](https://github.com/Euro-Office) (or another WOPI editor) with WOPI enabled, next to Inkspace on a private network. Browsers reach it through the reverse proxy, and it reaches Inkspace on port `3001`. Set these for Inkspace:

```bash
EDITOR_URL=http://euro-office
EDITOR_PUBLIC_URL=https://office.example.com
WOPI_URL=http://inkspace-api:3001
```

**Do not publish port `3001`**, and do not forward to it from the proxy. Euro-Office accepts only the first WOPI host it serves, unless its `ipfilter` rules name others. Remember that when you change `WOPI_URL`.

By default Euro-Office hands a document over only when its last editor closes it. Let it save while people type, so that a conflict or a source that is down shows up early. Put this in `/etc/euro-office/documentserver/local.json`:

```json
{
  "services": {
    "CoAuthoring": {
      "autoAssembly": { "enable": true, "interval": "1m" }
    }
  }
}
```

## Encrypted Documents

Set `AUTH_VAULT=true` to let people [encrypt Inkspace Storage](./adr/009-end-to-end-encryption.md). To open encrypted documents they also need the [browser editor](./adr/010-browser-editor.md). Install it on the host, where it downloads about 600 MB and keeps about 340 MB:

```bash
bash scripts/install-browser-editor.sh /srv/inkspace/browser-editor
```

Add `-v /srv/inkspace/browser-editor:/browser-editor:ro` and `-p 127.0.0.1:3002:3002` to `docker run`, and these settings:

```bash
AUTH_VAULT=true
BROWSER_EDITOR_DIR=/browser-editor
BROWSER_EDITOR_URL=https://documents.example.net
```

Forward that address to port `3002` with HTTPS. **It must be another origin than the web app.** Best is another domain, because then no cookie or browser process is shared. The proxy must keep the `Content-Security-Policy` and `Origin-Agent-Cluster` headers of the editor and add no `X-Frame-Options`. Run the script again when an upgrade of Inkspace needs a new version. Inkspace does not start without the version it works with.

## Migrations

By default (`AUTO_MIGRATE=true`), startup applies pending [migrations](./adr/002-database-migrations-and-seed.md) under a PostgreSQL advisory lock before binding the HTTP port. The database account needs schema migration privileges. Back up persistent data before upgrading. Startup never seeds data or changes roles.

To use an API account without schema privileges, run a one-off command with separate migration credentials before starting each release.

```bash
docker run --rm --read-only --env-file /etc/inkspace/migrate.env inkspace-api migrate
```

This invokes `/server migrate` and exits. Supply the same database and environment settings as the API with a user allowed to apply SQL. Only set `DB_READONLY_USER` and `DB_READONLY_PASSWORD` on this command if you also want to manage the readonly role.

Set `AUTO_MIGRATE=false` in the API environment and grant the runtime user `SELECT` on `_sqlx_migrations` alongside its application permissions. This mode requires an exact match between successful migration records and the embedded versions and checksums. Even an empty starter needs the history table created by the manual command. Missing history, a mismatch or a database failure stops startup before the server listens.

## Health Checks

Probe the server from the host or proxy. The runtime image has no shell or HTTP client.

| Probe | Path |
| --- | --- |
| Liveness | `GET /health` |
| Readiness | `GET /health/ready` returns `503` if PostgreSQL becomes unreachable after startup |

On `SIGTERM` the server stops accepting connections, gives in-flight requests 8 seconds to finish, drops the rest and closes the pool. `docker stop` kills a container after 10 seconds, so raise its `--time` together with `Limits::shutdown` in `apps/api/src/helpers/serve.rs`.

## Web App

```bash
make tools          # once: the compiler target and command for WebAssembly
pnpm install --frozen-lockfile
make wasm
PUBLIC_API_URL=https://api.example.com pnpm --filter @inkspace/web build
```

`PUBLIC_API_URL` has to be the `AUTH_PUBLIC_URL` of the API, or nobody can sign in.

Serve `apps/web/dist` from a static host with a fallback to `index.html` for client-side routes. [pwa.md](pwa.md#serving-it) has the headers that the installed web app needs. Use HTTPS. The editor runs in a frame from `EDITOR_PUBLIC_URL`, so a `Content-Security-Policy` needs that origin in `frame-src` and `form-action`. For encrypted documents, **set `frame-src`** to the origins of both editors, so that a harmful document cannot send the frame of the editor elsewhere, and add `'wasm-unsafe-eval'` to `script-src`. Add the web origin (`https://app.example.com`) to the API's `CORS_ALLOWED_ORIGINS`.
