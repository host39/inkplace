# Linux App

Inkspace in a window of its own, for 64-bit Intel and AMD computers. It shows the web app of your server through the [shared shell](../../packages/native/README.md).

## Install

Get the package from a [release](https://github.com/host39/inkspace/releases), or from the artifacts of the [Apps workflow](https://github.com/host39/inkspace/actions/workflows/native.yml).

| Package | For |
| --- | --- |
| `.deb` | Ubuntu 22.04, Debian 12 and newer: `sudo apt install ./inkspace-*.deb` |
| `.AppImage` | Other systems with glibc 2.35 or newer: make it executable and start it |

Type the address of your server, for example `office.example.com`. If its certificate is self-signed, compare the fingerprint with the one on the server before you trust it:

```bash
openssl x509 -in certificate.pem -noout -fingerprint -sha256
```

**Change Server** in the account menu leads back to this page, which also lists the certificates you trust. Removing one restarts the app.

## Build

```bash
sudo apt install libwebkit2gtk-4.1-dev librsvg2-dev libxdo-dev libssl-dev patchelf file xdg-utils
make desktop
```

The packages are in `packages/native/target/release/bundle`. Start the app from the source with `pnpm --filter @inkspace/dap tauri dev`. `http://localhost:4000` is accepted as an address.

## Limits

- Security keys do not work in WebKitGTK. Use another second factor or a browser.
- Tested on X11, not on Wayland.
