# Native Shell

What the [Linux](../../apps/dap/README.md) and the [Android](../../apps/apk/README.md) app share: a window that shows the web app of a server, the page where people choose the server, and the certificates they trust. The reasons are in [ADR-012](../../docs/adr/012-linux-and-android-apps.md).

| Path | What it does |
| --- | --- |
| `src/address.rs` | Checks the address a person types, and whether something answers there |
| `src/certificate.rs` | Reads a certificate and its fingerprint |
| `src/settings.rs` | The server and the trusted certificates, in `settings.json` of the app |
| `src/shell.rs` | Which page the window shows, and when it asks about a certificate |
| `src/commands.rs` | What the pages may ask of the app |
| `src/platform/` | How WebKitGTK and the Android WebView report and accept certificates |
| `capabilities/connect.json` | The permissions of the page below. A server gets its two in `shell::welcome` |
| `page/` | The page for the address and the certificates, with the components of `apps/web` |

The web app knows about the apps in one file, `apps/web/src/device/app.ts`.

## Workspace

The apps and this crate are a Cargo workspace of their own, with their own `Cargo.lock` and `target`, because they need WebKitGTK or the Android NDK and the server does not.

```bash
make native-check   # format, Clippy and tests of all three
```

This needs the [packages for the Linux app](../../apps/dap/README.md#build). Code for Android is compiled only by the Android build.
