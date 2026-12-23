# Data on the Server

What an Inkspace server stores, field by field, and what [end-to-end encryption](./adr/009-end-to-end-encryption.md) covers. This page follows the schema and the code as of December 2026. Accounts, sessions and keys are in [RSAuth's page](https://github.com/atb00ker/rsauth/blob/main/docs/server-data.md).

Encryption covers Inkspace Storage. It is a switch for the whole account and off by default. Folders of the server, Nextcloud and OxiCloud belong to other programs and cannot be encrypted by Inkspace.

## Fields

| Data | Where | Encryption off | Encryption on |
| --- | --- | --- | --- |
| Documents in Inkspace Storage | `DATA_DIR/files/<user id>` | Readable | Encrypted, in `DATA_DIR/encrypted` |
| Name, folder, size and time of these documents | The folder itself | Readable | Encrypted, in `encrypted_files.sealed` |
| Documents in folders, Nextcloud and OxiCloud | There. Inkspace keeps no copy | Readable | Readable |
| `opened_documents` | Source, path and time of what somebody opened last | Readable | Readable for other sources. Encrypted documents never get here, the browser remembers them |
| `edits` | Source, path, person, times, locks and checksums of documents in the editor | Readable, 7 days after closing | Readable for other sources |
| Changes that wait to be saved | `DATA_DIR/spool` | Readable | Readable for other sources |
| `edit_grants` | Person and rights of an editor window | The token is hashed | The token is hashed |
| `connections` | Server, account id and name | Readable | Readable |
| `connections.credential` | Token or password of the connected account | Sealed by the server with `SECRET_KEY` | The same, because the server uses it without the person |

## Fields That Are Never Encrypted

| Field of `encrypted_files` | Why the server needs it | What it tells |
| --- | --- | --- |
| `user_id`, `id` | Finds the files of an account | How many files there are |
| `revision`, `content_id` | Refuses a save that is based on an earlier version | How often a document was saved. The time is on the file in `DATA_DIR` |
| `kid` and the size | Refuses content under a replaced key | The size of a document is exact |

## Where End-to-End Encryption Does Not Apply

| Case | Why |
| --- | --- |
| The document server | It opens and converts documents, so it reads them. Encrypted ones open in an editor in the browser |
| Folders, Nextcloud, OxiCloud | Their own programs must read the files |
| Search | The words go to the server, because it searches the other sources. Encrypted documents are searched in the browser |
| The [assistant](./adr/011-search-and-assistant.md) | The model reads the question and excerpts of documents that the server can read. Nothing is stored |
| Working on a document together | Not available for encrypted documents |
| Sign-in and administration | The server does these before anybody unlocks |

## Leftovers and Copies

- Turning encryption on deletes each readable file after its encrypted one is stored, and its entry in `opened_documents`.
- The path of a document that was in the editor shortly before stays in `edits` for up to 7 days.
- A late save of the document server can create a readable copy. An open window with the key encrypts it.
- Backups from before and unused space on the disk can hold readable files.
- Text of documents that the server searched stays in its memory for a while, never on the disk.
- The request log has the method, path, status and duration of each request, never a body or query. The web app sends names of documents in the query or body, so they are not in the log.

## Differences From the Design

Found while writing this page and not changed.

1. ADR-009 does not say that `edits` keeps the path of a newly encrypted document for up to 7 days.
