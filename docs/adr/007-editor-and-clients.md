# ADR-007: Editor and Clients

## Status

Accepted

## Context

Inkspace shows and edits office documents, but it does not write an office editor of its own ([requirements](../product/requirements.md)). It needs an existing editor for the browser and a plan for phones and desktops (#3). The candidates named in the requirements were Euro-Office, the ONLYOFFICE components and GenOffice. Collabora Online joined them, because it is the other established editor that a server can embed.

## Decision

### Editor

**Inkspace speaks WOPI, and Euro-Office is the editor it is built and tested with.**

WOPI is the protocol office editors use to load, lock and save files of another server. Inkspace implements the host side once ([ADR-008](./008-document-hub-and-saving.md)). Which editor is on the other side is a setting (`EDITOR_URL`), not a dependency: Inkspace reads the types of files the editor supports from its discovery document and links to no editor code.

| Candidate | Finding |
| --- | --- |
| [Euro-Office](https://github.com/Euro-Office) | A fork of the ONLYOFFICE document server under AGPL-3.0, with a container image. It speaks WOPI with proof keys. Word, Excel and PowerPoint files were edited in it and saved back to every kind of source. **Chosen** |
| ONLYOFFICE Docs | The origin of Euro-Office, with the same WOPI interface. The free Community edition should work the same way but is untested |
| Collabora Online | Based on LibreOffice, MPL-2.0, speaks WOPI. A valid alternative and the better choice for OpenDocument files. Untested with Inkspace |
| GenOffice | Apache-2.0, but an alpha desktop application without a server. A browser cannot embed it |

**License.** Euro-Office runs as its own container, and Inkspace talks to it over the network. The project behind ONLYOFFICE disputes that a fork may drop the additional terms (section 7 of the AGPL) it attached to its code, such as keeping its logo. This does not touch the code of Inkspace, but whoever offers Euro-Office to others should know about the dispute. Moving to another WOPI editor is a change of one setting.

**AI features** of an editor stay off by default and are out of scope here.

### Clients

**The desktop and phone clients are Tauri shells around the web app** (#6, #7, #8), like in the other projects of this template. The editors come with a web interface that also works in a web view, so a native client would only repeat what the web app does. The ONLYOFFICE and Collabora mobile apps were not adapted: each is tied to its own editor and server, and neither knows the sources of Inkspace. [ADR-012](./012-linux-and-android-apps.md) has the details.

## Consequences

### Positive

- One implementation of loading, locking and saving serves every editor and every source.
- The heavy part, the document server, is optional and can run on another machine.
- A client gets new features with the web app.

### Negative

- The document server is large: it used about 900 MB of memory with a few documents open. Inkspace itself needs a small fraction of that.
- Editing needs a connection to the document server. Documents cannot be edited offline.
- Euro-Office only shows some old formats, such as `.doc`, `.xls` and `.ppt`. Inkspace opens those read only.

### Neutral

- The editor must be reachable by the browser and must itself reach the WOPI port of Inkspace.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| The JavaScript API of ONLYOFFICE with callbacks | Works with one family of editors only |
| An editor that runs entirely in the browser | No editing together and more limits. Encrypted documents need one all the same ([ADR-010](./010-browser-editor.md)) |
| Converting documents to an own format | Loses formatting, and the file would no longer be the original |

## References

- [WOPI protocol](https://learn.microsoft.com/en-us/microsoft-365/cloud-storage-partner-program/rest/)
- [ADR-006: Nextcloud and OxiCloud In-Place Editing](./006-nextcloud-and-oxicloud-in-place-editing.md)
