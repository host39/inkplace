# ADR-012: Linux and Android Apps

## Status

Accepted

## Context

The clients are Tauri shells around the web app ([ADR-007](./007-editor-and-clients.md)). Two questions were left open: where the web app in them comes from, and how a person trusts a self-signed certificate without turning verification off (#6, #8). A server at home often has such a certificate, and Inkspace uses up to four addresses: the web app, the API, the document server and the browser editor.

## Decision

### The App Shows the Web App of the Server

The window opens the address of the server, as a browser would. The app itself brings one page, where people type the address and decide about certificates (`packages/native/page`).

- A client always fits its server, and new features arrive with the server.
- The API and the editors see the same origin as in a browser, so no server setting exists for the apps.
- The app recognizes Inkspace by `<meta name="application-name" content="Inkspace">`. Only then does the page get two commands of the app: save a file, and go back to the choice of the server. It may also open web, mail and phone links outside the app. The permission names the origin of this server, and no other page or frame has it.
- The window has no address bar, so it stays at the server. Every other page opens in the browser of the system.
- Addresses need `https://`, except on the same device.

### A Certificate Is Trusted One by One

The system decides first. When it refuses a certificate, the app shows the address, the issuer, the end date and the SHA-256 fingerprint, and the person decides.

- Trust covers **exactly this certificate at exactly this address**. It never makes a certificate authority trusted, and it never turns the check off.
- The connection ends before anything is sent, until the person trusts the certificate.
- Another certificate at a trusted address is refused, and the question then says that it changed.
- A certificate that is out of date cannot be trusted.
- The API and the editors ask with their own address when the web app first needs them. Declining one leaves the rest working, and the app does not ask again until the next connection.
- The choices are in the settings file of the app, and the first page can remove them.

WebKitGTK keeps the exceptions itself (`allow_tls_certificate_for_host`). On Android the `WebViewClient` compares the certificate on every refusal.

## Consequences

### Positive

- The apps are small and have almost no code for features.
- Encrypted accounts, both editors and the sources work as in a browser.

### Negative

- Without the server the app shows only its first page.
- The server delivers the code that decrypts [encrypted documents](./009-end-to-end-encryption.md), as it does in a browser. An app with its own copy of the web app could protect against a server that changes this code.
- The web views have no security keys. Accounts that need one use a browser.
- A sign-in page of a proxy in front of Inkspace is another page, so it opens in the browser and the app cannot get past it.
- Signing in to a source with OAuth2 needs the browser, so the apps offer the other ways only. A source connected in a browser works in the apps too.

### Neutral

- WebKitGTK cannot forget an exception while it runs, so the Linux app restarts when a certificate is removed.

## Alternatives Considered

| Alternative | Why rejected |
| --- | --- |
| The web app inside the app | The API would have to allow the origins of the apps, the app would need a way to find the API, and app and server could be of different versions. It remains the way to go if encrypted documents must be safe from the server itself |
| Trusting a certificate authority | One wrong authority can speak for every address. People who run their own can install it in the system, and both apps accept it from there |
| Trusting a host with any certificate | This turns the verification off for that host |
| A dialog of the system for the question | It cannot show the fingerprint well on both systems |
