# Requirements Traceability

Maps each requirement in [requirements.md](requirements.md) to the issue that delivers it, behavior already in the repository, or a deliberate defer or out-of-scope decision. [idea.md](idea.md) and [requirements.md](requirements.md) are copied unchanged from issue #2, including their sentence-case headings and inline `<code>` tags; decisions made since then are noted here, not edited into them.

## Existing Implementation

The API and the web app cover finding, opening, editing and saving documents in Inkspace Storage, folders of the server, Nextcloud and OxiCloud ([ADR-008](../adr/008-document-hub-and-saving.md)). People can encrypt Inkspace Storage end to end and still edit them ([ADR-009](../adr/009-end-to-end-encryption.md), #25 and #26). Apps for Linux (#8) and Android (#6) show the web app of a server and let people trust its certificate ([ADR-012](../adr/012-linux-and-android-apps.md)).

## Decisions That Narrow the Requirements

- [ADR-006](../adr/006-nextcloud-and-oxicloud-in-place-editing.md) (#10): Inkspace is the WOPI host for every file it edits and reaches each source over WebDAV with the person's own credential, behind one `Source` port. The editor never talks to a source directly, so a save always lands in the original file.
- Owner decisions of 2026-12-19, recorded in ADR-006: OxiCloud joins Nextcloud as a source; no "Open in Inkspace" entry inside Nextcloud; no public share links for now, only files in the person's own account; sources sign in with app passwords and OAuth2.
- [ADR-007](../adr/007-editor-and-clients.md) (#3): Euro-Office is the tested editor, connected over WOPI so another one can replace it. Clients are Tauri shells around the web app.
- Before 1.0.0 there is no backward compatibility: no migration paths or legacy fallbacks are planned for any of the items below.

## Find and Open Work

| Requirement | Covered by |
| --- | --- |
| Sign in once, one account | #4 (hub), with sign-in from RSAuth as in the shared template (#1) |
| Combined library, narrowed by source or document type | #4; source filter for Nextcloud in #11 |
| Files stored on the service and configured server paths | #4 |
| Nextcloud | #11 (browse), #12 (open by link, save in place) |
| OxiCloud (added after #2) | #13 |
| OneDrive | #15 (research, then build if feasible) |
| Other possible sources | Deferred: each new source gets its own issue on the `Source` port |
| Clear list or grid, open in an appropriate editor | #4 (list and grid), #5 (editor per document type) |
| Person can tell where the source file lives | #4 acceptance criteria, #11 (Nextcloud path), #13 |
| Never silently copy while appearing to edit the original | ADR-006, #5, #12, #13 |
| Edit in the browser with an existing editor and verify where the save went | #5, #12, #13 |
| Unavailable source or view-only item shown without disrupting other sources | #11 (unreachable server, view-only file), #12, #13 |
| No promises about editor or integration capabilities before they are verified | #3 (editor research), ADR-006 (source research); each build issue's tests |
| Rust browsing server with document, spreadsheet and presentation entry points | #4 |
| `office`, `docs`, `sheets`, `slides` hostnames | #4, as optional deployment choices; the names are placeholders |
| Vetted document server integrated in the manner of Nextcloud's editor integration | #3 (choice), #5 (integration, WOPI per ADR-006) |
| Compare EuroOffice, OnlyOffice components and GenOffice, including AI integration | #3, answered in ADR-007; the assistant of ADR-011 works with any model server |

## Trusted Clients and Sensible Resource Use

| Requirement | Covered by |
| --- | --- |
| Phone client: sign in, browse, open and edit | #6 (Android); #7 (iOS, human-blocked) |
| Desktop client: sign in, browse, open and edit | #8 |
| Adapt an existing client rather than rewrite | #3 (client strategy), then #6, #7, #8 |
| Deliberately trusted self-signed certificate, verification never disabled | Clients: #6, #7, #8. Server to source: #11, #13 |
| No external hosted identity or storage required to see self-hosted files | #4 (RSAuth on the home-lab server), #6, #7, #8 |
| Evaluate editors and clients for trust, footprint, compatibility and integration | #3 |
| Verify product boundaries, source provenance and resource use in the initial research | #3 (editors and clients), ADR-006 (Nextcloud and OxiCloud provenance) |

## What to Validate

| Check | Covered by |
| --- | --- |
| Sign in and find documents from two distinct sources | #4 (files on the service) with #11 (Nextcloud) |
| Open and save a document, spreadsheet and presentation with correct permissions | #5 (files on the service), #12 (Nextcloud), #13 (OxiCloud) acceptance criteria |
| Repeat a supported workflow on a phone | #6 (Android); iOS in #7 waits on its human-blocked label |
| A disconnected source does not make the rest unusable | #11 (unreachable server test), #4 |

## Gaps and Follow-Ups

- OneDrive had no issue: filed as #15.
- iOS (#7) is labeled human-blocked, so the phone validation runs on Android only until the owner removes the label.
