# ADR-006: Nextcloud and OxiCloud In-Place Editing

- Status: Accepted (research for #10; owner decisions of 12-19 applied, open questions below)
- Date: 2026-12-19
- Feeds: #4 (document hub), #5 (browser editing), #11, #12, #13
- Related: [ADR-007](./007-editor-and-clients.md) (editor), [ADR-008](./008-document-hub-and-saving.md) (saving)

## Context

Inkspace must open a document that lives in Nextcloud or OxiCloud, edit it in the browser and save a new version back to the same file, without silently copying it elsewhere ([requirements](../product/requirements.md)). This was written before the editor was chosen (#3, now [ADR-007](./007-editor-and-clients.md)). Every candidate (Collabora Online, ONLYOFFICE and its EuroOffice fork) speaks WOPI as a client, so this ADR is written against WOPI.

Owner decisions (12-19), recorded on #10 to #13:

- No "Open in Inkspace" entry inside Nextcloud's file view. Files open only from a link a person pastes or clicks in Inkspace.
- No public share links for now. Only files in the person's own account (including files shared with that account) are in scope.
- Sign-in supports both app passwords and OAuth2.

## Decision

### One Integration Model for Both Sources

**Inkspace is the WOPI host for every file it edits, and reaches each source over WebDAV with the person's own credential.**

```text
browser -> Inkspace (WOPI host, locks, tokens) -> source over WebDAV (Nextcloud or OxiCloud)
              ^
              +-- editor (WOPI client) calls /wopi/files/{id} on Inkspace
```

- The editor only ever talks to Inkspace. Inkspace maps `GetFile` to a WebDAV `GET` and `PutFile` to a conditional WebDAV `PUT` on the source file, so the saved bytes land in the original file and become a new version there.
- The same WOPI host serves files uploaded to Inkspace itself and later sources (server paths, OneDrive), so #5 builds it once, independent of any source.
- A source sits behind a `Source` port (list, stat, resolve link, read, conditional write, lock, unlock, refresh lock). Nextcloud and OxiCloud share one WebDAV adapter; the differences below are small per-source settings, not separate protocols.

### Rejected Options

| Option | Why not |
| --- | --- |
| Reuse the source's own WOPI host (Nextcloud `richdocuments`, OxiCloud `/wopi/*`) | Its tokens are minted for the editor that source is configured with, inside its own web session. Inkspace would need the source admin to point that host at Inkspace's editor, could not mix sources in one editor, and would depend on each source's office app being installed and configured. |
| ONLYOFFICE connector callback model | Ties Inkspace to one editor family and duplicates what WOPI already gives every candidate in #3. |
| Register Inkspace as an editor inside Nextcloud (Direct Editing API, `files` handler) | Out of scope by owner decision: no "Open in Inkspace" entry in Nextcloud. |
| Download, edit a local copy, upload on close | Breaks the "do not silently copy" requirement and loses locking for the editing session. |
| OxiCloud REST API instead of WebDAV | It has a good conditional write (`PUT /api/files/{id}/content`, `If-Match` on a BLAKE3 hash, `412` on mismatch) but no lock call. WebDAV gives one code path with Nextcloud. Kept as a fallback for #13 (see open questions). |

## Source Facts

### Nextcloud

- **Files:** WebDAV at `remote.php/dav/files/<user-id>/<path>`. `PROPFIND` properties used: `oc:fileid`, `d:getetag`, `oc:permissions` (`R` share, `G` read, `W` write, `D` delete, `N` rename, `V` move, `C`/`K` create), `oc:size`, `d:getcontenttype`, `d:getlastmodified`, `nc:mount-type` and the `nc:lock*` properties.
- **Search:** WebDAV `SEARCH` on `remote.php/dav` with a `basicsearch` body scoped to `/files/<user-id>`; a `where` on `oc:fileid` turns a file id into a path. Unified search (OCS) is for people, not for the client, and is not used.
- **Versions and trash:** every `PUT` creates a version (`files_versions`), visible under `remote.php/dav/versions/<user-id>/versions/<fileid>`. Inkspace does not write versions itself; it shows the source's history read only (later work).
- **Sharing (OCS):** not needed. Files shared with the person already appear in their WebDAV tree; public links are out of scope.
- **Locking:** the `files_lock` app (capability `files.locking`, plus `files.api-feature-lock-type`) adds three lock types: `0` user, `1` app, `2` token. A native WebDAV `LOCK` creates a token lock; any write must then carry the token. Its default timeout is none (`lock_timeout = -1`), so Inkspace always asks for a timeout. Without `files_lock`, Nextcloud answers `LOCK` with a fake lock for Windows clients that locks nothing, so **Inkspace trusts a lock only when the capability is present.**
- **External storage:** files on an external mount (`nc:mount-type` is `external`) may change behind Nextcloud's back, and locks are not enforced on the backend. Lost-edit reports with office apps cluster there. Inkspace opens them with a visible warning and relies on the `ETag` check alone.
- **Auth:**
  - **App passwords**, preferably fetched with **Login Flow v2** (`POST /index.php/login/v2`, the person signs in in their browser, Inkspace polls and receives `server`, `loginName`, `appPassword`). Pasting an app password by hand stays as the fallback. Revoke with `DELETE /ocs/v2.php/core/apppassword` (`OCS-APIRequest: true`) when the person removes the source.
  - **OAuth2** (`oauth2` app): the Nextcloud admin registers Inkspace as a client with its redirect URI; confidential client, authorization code flow, no PKCE, access tokens last one hour, and each refresh replaces both tokens. There is no scope negotiation: a token reaches the whole account. Endpoints `/apps/oauth2/authorize` and `/apps/oauth2/api/v1/token` (with `index.php/` when pretty URLs are off). The web server must pass `Authorization` to PHP.
  - Neither method can narrow access to files only; Inkspace says so on the connect screen.
- **Links accepted** (host and subpath must match a configured source):
  - `/f/<fileid>` and `/index.php/f/<fileid>`
  - `/apps/files/files/<fileid>?dir=...&openfile=true` (current Files app)
  - `/apps/files/?dir=<dir>&openfile=<fileid>` (older Files app)
  - WebDAV URLs `/remote.php/dav/files/<user-id>/<path>` and `/remote.php/webdav/<path>`
  - Refused with a clear message: `/s/<token>` public shares, links to another user's WebDAV root, links to an unconfigured host.

### OxiCloud

- **Project:** the canonical repository is [AtalayaLabs/OxiCloud](https://github.com/AtalayaLabs/OxiCloud); `DioCrafts/OxiCloud` serves the same content and is the earlier name. MIT license, Rust (axum) and PostgreSQL, tagged releases with prebuilt binaries, more than 4,500 tests, and a self-described "co-developed with large language models" process. Its own status table marks WebDAV, OIDC and WOPI as ready and desktop or mobile sync clients as planned. Treat it as young: pin the version Inkspace is tested against.
- **Files:** WebDAV at `/webdav/` (the default personal drive), other drives under `/webdav/@drive/<uuid-or-name>/` (prefix configurable with `OXICLOUD_WEBDAV_DRIVE_LISTING_PREFIX`). RFC 4918 with `LOCK`/`UNLOCK`, strong `ETag`s, streaming `PROPFIND`, RFC 6578 `sync-collection`. Litmus compliance tests run in its CI.
- **Nextcloud compatibility layer** (`OXICLOUD_ENABLE_NEXTCLOUD`, off by default): `/remote.php`, `/ocs/`, `/status.php` and Login Flow v2. When it is on, the Nextcloud adapter can talk to OxiCloud unchanged; Inkspace still uses the native `/webdav/` path so it does not depend on an opt-in emulation.
- **REST API:** OpenAPI 3.1 at `/api/openapi.json`; files by id (`/api/files/{id}`, `/api/files/{id}/metadata`), conditional replace on `/api/files/{id}/content`.
- **WOPI:** OxiCloud is itself a WOPI host for Collabora or ONLYOFFICE (`/wopi/files/{id}`, 24 hour tokens, 30 minute locks). Not used by Inkspace (see rejected options).
- **Auth:**
  - **App passwords** (Profile, App Passwords; API `/api/auth/app-passwords`): revocable one by one, with scopes such as `oxicloud:files:rw`. Inkspace asks for `oxicloud:files:rw` only.
  - **OAuth2:** OxiCloud is not an OAuth2 authorization server; that is an unchecked roadmap item. What it has is the **RFC 8628 device authorization grant** (`/api/auth/device/authorize`, `/api/auth/device/token`, approval in the browser) returning an access and refresh token. Its own docs say requested scopes are not enforced yet. `/webdav/` accepts these tokens.
  - OIDC in OxiCloud is for its own browser sign-in against an identity provider; it gives third parties nothing.
- **Links accepted:** WebDAV URLs under `/webdav/` (including `@drive/...`). The links of the web interface name a file by its id; Inkspace asks `/api/files/{id}` for the name and finds the path with a search.

## Locking and Saving

1. **Open:** `PROPFIND` the file. Refuse editing (open read only) unless the person can write (`oc:permissions` contains `W`, or OxiCloud's write grant). Record the `ETag`, size and last modified time in the editing session.
2. **Lock:** when the source supports real locks (Nextcloud with `files.locking`, OxiCloud always), take a native WebDAV `LOCK` with `Timeout: Second-1800` and keep the lock token with the edit in the database (it is worthless without the account). Refresh it while the WOPI lock is alive. If the file is already locked by someone else (`423`), open read only and show who holds it (`nc:lock-owner-displayname`).
3. **WOPI lock:** Inkspace keeps its own WOPI lock table (`Lock`, `GetLock`, `RefreshLock`, `Unlock`, `UnlockAndRelock`, 30 minute expiry) and mirrors it to the source lock above. A WOPI lock mismatch answers `409` with `X-WOPI-Lock`.
4. **Save (`PutFile`):** WebDAV `PUT` with `If-Match: <recorded ETag>` and, when locked, the lock token in an `If` header. On success record the new `ETag` and return it as `X-WOPI-ItemVersion`.
5. **Conflict (`412`, or the `ETag` changed outside the session):** never overwrite. Answer the editor with its "changed in storage" signal (Collabora: `409` with `COOLStatusCode` `1010` after comparing `X-COOL-WOPI-Timestamp` to `LastModifiedTime`; #5 maps the chosen editor). The person chooses **reload** (drop edits), **save as copy** (`<name> (Inkspace conflict <date time>).<ext>` in the same folder, shown with its location) or **overwrite** (an explicit second `PUT` against the new `ETag`). If the session ends without a choice, Inkspace writes the conflict copy and tells the person where it is.
6. **Close:** `UNLOCK` the source and drop the WOPI lock. Stale locks expire through their timeout.
7. **Source down mid-session:** keep the edits on the disk of Inkspace, try again every minute, and show the source as unavailable without affecting other sources.

Autosaves create a Nextcloud version each time. #5 sets the editor's autosave interval with this in mind (Collabora marks autosaves with `X-COOL-WOPI-IsAutosave`).

## WOPI Host Rules

- `CheckFileInfo` returns `BaseFileName`, `Size`, `OwnerId`, `UserId`, `UserFriendlyName`, `Version` (a counter, because the `ETag` also changes with a lock), `UserCanWrite` (from source permissions), `SupportsLocks`, `SupportsGetLock`, `SupportsUpdate`, `ReadOnly`, and the source name so the editor shows where the file lives.
- Access tokens: 256 bits of randomness, opaque, stored hashed, bound to one person, one source, one file and one permission, with `access_token_ttl` of at most 10 hours. They end when the account is disabled or the document is closed ([ADR-008](./008-document-hub-and-saving.md) says why signing out does not end them).
- Verify WOPI proof keys (`X-WOPI-Proof`, `X-WOPI-ProofOld`, `X-WOPI-TimeStamp`) against the editor's discovery document when the editor sends them; refuse requests older than 20 minutes.
- `/wopi/*` is reachable by the editor server only (internal route or address allowlist), never listed in the public API, and its query strings (which carry `access_token`) are never logged.

## Security

- **Credentials:** one credential per person and source, sealed at rest with an authenticated cipher keyed by the server secret, with the person and source ids as associated data; never logged, never sent to the browser. OAuth2 refreshes are single flight per credential and the new pair is stored atomically, because Nextcloud invalidates the old pair on each refresh.
- **Least privilege:** ask for a dedicated app password named "Inkspace", never an account password; OxiCloud scope `oxicloud:files:rw`; Inkspace never needs an admin account.
- **Server URLs and SSRF:** sources are home-lab servers, so private addresses cannot simply be blocked. The operator lists allowed source hosts in Inkspace's configuration; a person can only connect to those. Outbound requests use `https` (plain `http` only for hosts the operator marks so), follow no redirect to another host, always refuse link-local and cloud metadata ranges, and cap response size and time.
- **Self-signed certificates:** a source may carry its own trusted CA certificate or a pinned certificate fingerprint, set by the operator; certificate verification is never turned off.
- **Links:** a pasted link is parsed against the configured sources only; Inkspace never fetches an arbitrary URL to find out what it is.

## Build Issues: Scope and Order

The order stays: #3 editor, #4 hub, #11, #5, #12, #13.

- **#11 Browse Nextcloud (read only):** the `Source` port, the shared WebDAV adapter, `PROPFIND` listing and `SEARCH`, both auth methods (Login Flow v2 app password, pasted app password, OAuth2), sealed credentials, the source host allowlist and certificate trust, and capability detection (`files.locking`). Add: Nextcloud OAuth2 needs a client registered by the Nextcloud admin.
- **#5 Browser editing:** the WOPI host, tokens, proof keys, WOPI lock table and the editor's conflict signal, first against files stored in Inkspace.
- **#12 Open by link and save in place (Nextcloud):** link parsing, source locks, conditional `PUT`, the conflict choices and conflict copy, external storage warning, unlock on close.
- **#13 OxiCloud:** a configuration of the same adapter (`/webdav/` base, drives, app password scope, device authorization grant), the web UI link format, and the open questions below that need a running OxiCloud.

## Open Questions for the Owner

1. **OxiCloud and OAuth2:** OxiCloud has no OAuth2 authorization server. Accept its device authorization grant as the OAuth2 option for OxiCloud (default taken), or ship app passwords only until OxiCloud adds OAuth2?
2. **Conflict default:** when a save conflicts and the person makes no choice, write a visible conflict copy beside the original (default taken), or keep the edits in Inkspace until they choose?
3. **No real locks:** for Nextcloud without `files_lock` and for external storage, allow editing with a warning and `ETag` checks only (default taken), or open read only?
4. **Nextcloud OAuth2 setup:** fine that each Nextcloud server needs its admin to register Inkspace as an OAuth2 client, with Login Flow v2 as the no-admin path?

## Verified During the Build

Checked against Nextcloud 35.0.4 and OxiCloud 0.10.1 on 2026-12-22.

- **Nextcloud:** `LOCK` and `UNLOCK` give the file a new `ETag`, so a changed `ETag` alone is no conflict. Files shared without the right to edit lack `W` in `oc:permissions`. While Inkspace holds the lock, other writes get `423`. Disconnecting with `DELETE /ocs/v2.php/core/apppassword` also ends an OAuth2 session. `If-Match` on external storage was not tested.
- **OxiCloud:** `/webdav/` accepts the tokens of the device grant. Every drive is reachable under `/webdav/@drive/<name>/`, and `/api/drives` tells the role of the person in each. The server forgets its locks when it restarts and then answers `412` to a write that names one, so Inkspace takes the lock again and compares the content before it calls that a conflict.
- **Euro-Office:** sends proof keys, and always a lock with a save, except for the first save of an empty file. The last save arrives a few seconds after the window closed. It retries on `5xx` and gives up on `409`.

## Sources

- Nextcloud admin manual, [OAuth2](https://docs.nextcloud.com/server/latest/admin_manual/configuration_server/oauth2.html), and developer manual, [Login Flow](https://docs.nextcloud.com/server/latest/developer_manual/client_apis/LoginFlow/index.html) and [WebDAV](https://docs.nextcloud.com/server/latest/developer_manual/client_apis/WebDAV/index.html). The docs host was not reachable from the research session; facts come from search results and known client behavior, and #11 verifies them against a live server.
- [nextcloud/files_lock](https://github.com/nextcloud/files_lock) README: lock types, headers, properties, capabilities, timeout.
- [AtalayaLabs/OxiCloud](https://github.com/AtalayaLabs/OxiCloud): README, `LICENSE`, `docs/config/wopi.md`, `docs/guide/webdav.md`, `docs/guide/dav-client-setup.md`, `docs/config/oidc.md`, `example.env`, `TODO-LIST.md`, `resources/gen/openapi.json` (read from `main` on 2026-12-19).
- Microsoft [WOPI REST API](https://learn.microsoft.com/en-us/microsoft-365/cloud-storage-partner-program/rest/) reference and the Collabora Online [WOPI integration](https://sdk.collaboraonline.com/docs/advanced_integration.html) guide.
