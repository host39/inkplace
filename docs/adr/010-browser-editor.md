# ADR-010: Browser Editor

## Status

Accepted

## Context

The document server ([ADR-007](./007-editor-and-clients.md)) opens files on the server, so it cannot open files that the server must not read ([ADR-009](./009-end-to-end-encryption.md)). An encrypted document needs an editor that runs in the browser, and it should be the one people already know from their other documents.

## Decision

**Encrypted documents open in CryptPad's build of Euro-Office, which runs in the browser without a document server.** CryptPad uses it for its own encrypted documents. The converter between Office files and the editor's format is part of it, as WebAssembly.

| Candidate | Finding |
| --- | --- |
| [CryptPad's Euro-Office](https://github.com/cryptpad/onlyoffice-editor) with [x2t](https://github.com/cryptpad/onlyoffice-x2t-wasm) | The same editor and converter as the document server, under AGPL-3.0. **Chosen** |
| [GenOffice](https://github.com/genspark-ai/genoffice) | A desktop application. Running it in a browser is only a proposal in its repository |
| LibreOffice as WebAssembly | Another interface than the other documents have |

### Keeping It Apart

The editor is large, third-party code that opens untrusted documents. It gets one document at a time and nothing else.

- It has an **origin of its own** (`BROWSER_EDITOR_PORT`, `BROWSER_EDITOR_URL`), so the browser keeps it from the session and the key. Inkspace refuses to start when it shares the address of the web app.
- Its `Content-Security-Policy` lets it load only its own files and connect to nothing else. Only the web app can show it in a frame, in a sandbox without windows, forms or navigation of the page around it.
- The operator closes the last way out: `frame-src` in the policy of the [web app](../deployment-container.md#web-app) keeps the frame from leaving for another address with a document in it.
- The web app and the editor talk through one message channel. Only the web app loads, seals and saves.
- It asks for a process of its own, so a document that crashes the editor leaves the web app running.

### Saving

- Changes are saved two seconds after the last one, and at least every 20 seconds. A save that fails is tried again every 30 seconds and shows a notice until then.
- The new file must open in the converter before it replaces the stored one.
- When the file was changed elsewhere, the person saves a copy, drops the changes or downloads them.

### Installation

[`scripts/install-browser-editor.sh`](../../scripts/install-browser-editor.sh) downloads a fixed version, checks its SHA-512 and leaves out what Inkspace does not use. The editor is a program of its own under AGPL-3.0 beside Inkspace, with a notice that names its source and the changes. It is not part of this repository or of the image. The dispute about ONLYOFFICE's additional terms ([ADR-007](./007-editor-and-clients.md#editor)) applies to it too.

## Consequences

### Positive

- Encrypted and other documents look and work alike.
- Editing encrypted documents costs the server no memory. The files take about 340 MB of disk.

### Negative

- `.docx`, `.xlsx` and `.pptx` can be edited. Other formats, such as `.odt`, `.doc` and `.csv`, only open for reading.
- Some documents crash the editor, for example ones with embedded files or old Windows pictures (WMF, EMF). Inkspace says so, and the stored file stays as it was. Changes since the last save are lost then.
- Nobody can work on a document together with others.
- Printing from the editor is off. People download the file and print it.
- The back button of the browser can lose the last two seconds of changes. The one of Inkspace saves first.
- Results were checked by reading the saved files, not with Microsoft Office.

### Neutral

- Without the editor, encrypted documents can be stored, listed and downloaded but not opened.
- A new version of the editor needs a new version of the page that starts it (`apps/api/browser-editor`), and a test in a real browser.
