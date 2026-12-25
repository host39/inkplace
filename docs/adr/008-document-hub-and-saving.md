# ADR-008: Document Hub and Saving

## Status

Accepted

## Context

People keep documents in several places and want one list, one search, and a save that lands in the file they opened (#4, #5, #12, #13). Between the editor and the file there are networks and servers that fail, other people, and other programs. A save that silently overwrites someone's work, or that disappears, is the worst thing this product can do.

## Decision

### Sources

- Everything that holds documents implements one port, `Source`: Inkspace Storage (kept on the server), folders of the server that the operator lists, Nextcloud accounts and OxiCloud accounts ([ADR-006](./006-nextcloud-and-oxicloud-in-place-editing.md)).
- The combined list asks every source at the same time and waits at most 10 seconds for each. A source that fails is reported next to the results and does not hide the others. Inkspace keeps no index: what the sources say is always current.
- The operator lists the folders and servers in a file ([sources](../sources.md)). People can connect accounts only on those servers, so Inkspace never calls an address that a person made up.
- Files are deleted only in Inkspace Storage. The other sources have their own bin and history.

### Saving

1. Opening a document takes the lock of the source, if it has one. When someone else holds it, or the person may not write, the document opens read only and Inkspace says why.
2. Inkspace remembers the revision and the SHA-256 of the content the editor loaded: the **base**.
3. A save is written to the disk of the server first. Only then does Inkspace write it to the source, on the condition that the file still has the revision of the base.
4. When the revision differs, Inkspace compares the content. The same content under a new revision is no conflict (Nextcloud changes the revision when a file is locked). Different content is one, and nothing is overwritten.
5. A window that closed may send its last save late. If another window has loaded newer content by then, the save is a conflict too.
6. A save without changes writes nothing, so sources collect no empty versions.

| What happens | Result |
| --- | --- |
| The source does not answer | The changes wait on the server and are tried again every minute. After 24 hours they go to a copy in Inkspace Storage |
| The file was changed or deleted elsewhere | The person chooses: overwrite, keep both, or drop their changes |
| Nobody chooses | Five minutes after the editor closed, the changes go to a copy next to the file |
| Inkspace stops or crashes | The changes are on its disk and in the database, and are delivered after the start |

The copy is called `<name> (Inkspace conflict <time>).<ext>`. An open window goes on with the copy. The API tells for a week where changes of a document went.

Inkspace Storage of an encrypted account are saved by the browser instead ([ADR-009](./009-end-to-end-encryption.md)). A copy that this table puts in Inkspace Storage is plain until the browser encrypts it.

### The WOPI Endpoints

- They listen on a **port of their own** (`WOPI_PORT`), which only the editor needs to reach. Nothing on the public port answers under `/wopi`.
- A token opens one document for one person for 10 hours. It ends earlier with a new password and when the account is disabled. Only its hash is stored. Requests must also carry the signature (proof) of the editor when its discovery document has keys. A key that cannot be read stops editing instead of turning this check off.
- A file that several people open from a folder of the server is one document in the editor, so they work on it together. Inkspace Storage and connected accounts are always one person's.
- Signing out does not end an open editor window, because its last save arrives after the window closed. Disabling the account does. An account on another server stays connected until its documents are closed and saved.

### Credentials

Credentials for other servers are sealed with AES-256-GCM under `SECRET_KEY`, bound to the connection and the person, and are never sent to the browser. Tokens are renewed by one request at a time, since servers accept a refresh token once. Disconnecting deletes the credential and revokes it on the server where that is possible.

## Consequences

### Positive

- No failure along the way loses a save or overwrites unseen work.
- A new source only implements the port. Listing, editing, conflicts and recovery come with it.

### Negative

- Exactly one Inkspace process may run per database and data directory, because requests about one document take turns in memory.
- The combined list is as slow as the slowest source, up to the limit.
- Folders of the server have no locks. Inkspace says so when it opens a document there, and detects conflicts when it saves.

### Neutral

- Files of a deleted account stay in the data directory until the operator removes them.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| An index of all documents in PostgreSQL | Always a little out of date, and it would copy the names of private files into another place |
| Overwriting when the editor is newer | Loses the other person's work |
| Keeping edits only in the editor until the source answers | The editor gives up after a few attempts and then drops them |
