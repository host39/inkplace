# ADR-009: End-to-End Encryption

## Status

Accepted

## Context

Documents hold what an attacker looks for. The disks of the server are encrypted (LUKS), which protects a stolen disk but not a running server, its backups or whoever gets into it. Where the server does not need the data, only its owner should be able to read it.

## Decision

### What Can Be Encrypted

**Inkspace Storage, names and content, as a switch for the whole account that is off by default.**

| Data | Protection | Why |
| --- | --- | --- |
| Inkspace Storage of an encrypted account | End to end: the server stores sealed records and content | Only the owner opens them |
| Inkspace Storage of other accounts | None beyond the disk | The [document server](./007-editor-and-clients.md) must read them |
| Folders of the server, Nextcloud, OxiCloud | None beyond the source's own | They belong to other programs, which must read them |
| Credentials of connected accounts | Sealed on the server ([ADR-008](./008-document-hub-and-saving.md#credentials)) | The server uses them without the person |

Encrypted documents open in an editor that runs in the browser ([ADR-010](./010-browser-editor.md)). The document server never sees them.

### Keys

Keys, formats and the checks on both sides come from RSAuth ([vault](https://github.com/atb00ker/rsauth/blob/main/docs/adr/007-e2ee-vault.md), [records and files](https://github.com/atb00ker/rsauth/blob/main/docs/adr/023-shared-record-encryption.md)). Inkspace writes no cryptography. `packages/vault` is the client side as WebAssembly.

- The sign-in password, a recovery key and security keys each unlock the vault. The password never reaches the server ([OPAQUE](https://github.com/atb00ker/rsauth/blob/main/docs/adr/011-opaque-password-authentication.md)).
- The recovery key is shown once, and the person confirms it before anything is encrypted. It can be replaced but not removed. **Without the password, the recovery key and a security key, the files are lost.** Nobody can reset that.
- The unlocked key stays in the memory of the open tabs of a browser, which hand it to each other. Reloading the only tab locks it.
- Each browser remembers how far the vault of a username has come, also after signing out. When the server later shows an older vault or none, Inkspace stops sending and asks the person. Encryption ends without a question only in the browser where the person turns it off. A signed statement that the key ended is not enough, because a server can refuse one, keep it, hide the vault later and show the statement. So every other browser asks once after encryption was turned off. Until the person answers, it sends nothing and keeps the key, and it goes on by itself when the vault is back.
- A session has to belong to the username that the person signed in with. Otherwise a server could answer as an account that is not encrypted, and get its files plain.

### Files

- A file has a random id. Its sealed record holds its path, size, time and the version of its content. The content is sealed in chunks for that id and version, so the server can neither swap files nor mix versions.
- Search, folders and lists are made in the browser. Names of files stand behind the `#` of addresses, which browsers do not send.
- A save names the revision it is based on, and the server refuses any other. New content is stored completely before the file points to it.
- An account with encryption cannot store plain files, open its files in the document server or save with a replaced key. The server checks this on each write.

### Turning On and Off

Every file moves on its own and always exists in at least one form, so an interruption only leaves some files to move. Opening Inkspace again goes on with them.

- **On.** The browser reads each plain file, seals it and stores it. The server then deletes the plain one. A file that a window still edits waits and is named until it is encrypted.
- **Conflict copies.** A save of the document server that arrives late can still become a plain copy in Inkspace Storage ([ADR-008](./008-document-hub-and-saving.md#saving)), because losing it would be worse. The next open window with the key encrypts it. Once everything was encrypted, a plain file can also be one that somebody with the server made up. Inkspace then names it to the person, never replaces a file with it and does not compare it with the encrypted ones, which would tell the server whether its guess was right.
- **Off.** Files become plain again, and the vault is deleted last. This is refused while there is a file that the key does not open. The browser asks the server whether it would delete the vault before it signs the end of the key. When the server refuses, the account stays encrypted, and the browser encrypts the files again.

## Consequences

### Positive

- Someone who reads the disks, the database or a backup gets neither names nor content.
- An operator can turn the feature on without deciding for anyone.

### Negative

- **The web app comes from the server.** Someone who controls the server can send a changed web app that takes the key, or name another address for the [browser editor](./010-browser-editor.md), unless the `frame-src` of the web app forbids it. Encryption protects against reading what is stored, not against that.
- Such a server can also withhold files, or show an earlier version of one. It cannot make or change any. A browser that has never unlocked the account has only the server's word on whether it is encrypted.
- The words of a search go to the server, because it searches the other sources with them.
- The server still sees how many files there are, about how large they are and when they change.
- Encrypting does not reach back: backups from before and free space of the disk can hold the plain files.
- Two people cannot work on an encrypted document together, and the limits of the [browser editor](./010-browser-editor.md#consequences) apply.

### Neutral

- Files of an encrypted account are in the folder `encrypted` of `DATA_DIR`. A backup needs it together with the database.
- There is no button for a new key. Turning encryption off and on makes one.
- Browsers need HTTPS or `localhost` for this, and a domain rather than an IP address for security keys.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| Encrypting Inkspace Storage with a key of the server | The key lies beside the data. It adds little to LUKS |
| Encrypting files in Nextcloud, OxiCloud or folders | Their own apps could no longer open them |
| Encrypting single files or folders | People would have to remember which is which, and names would leak through the plain ones |
| A separate passphrase | One more secret to forget. The password is already kept from the server |

## Security Review

Reviewed on 2026-12-22 against a server that lies. `apps/web/tests/encryption` plays that server. All findings are fixed:

| Severity | Finding |
| --- | --- |
| High | The server could answer as an account that is not encrypted, and files were then stored plain |
| Medium | When the server dropped a new vault, turning encryption on looked like a success |
| Medium | A plain file made up by the server became one of the person's files without a word |
| Low | With a made-up plain file, the server could test whether there is an encrypted file with that name and content |
| Low | After encryption was turned off, the server could bring the earlier vault back |
| Low | The server could confirm a change or the end of the vault and keep the earlier one |

Found on 2026-12-25, and fixed:

| Severity | Finding |
| --- | --- |
| Medium | The server could refuse the end of encryption, keep the signed statement, and later hide the vault and show the statement. The browser then stored files plain without a question |
