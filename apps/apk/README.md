# Android App

Inkspace for phones and tablets with Android 10 or newer (64-bit ARM). It shows the web app of your server through the [shared shell](../../packages/native/README.md).

## Install

Get the `.apk` from a [release](https://github.com/host39/inkspace/releases), or from the artifacts of the [Apps workflow](https://github.com/host39/inkspace/actions/workflows/native.yml), and open it on the phone. Android asks once whether the browser may install apps.

The app is signed with the debug key of the machine that built it. Android accepts an update only with the same key, so **uninstall the old version before you install one from another build**. Documents are on the server, and you sign in again.

Type the address of your server. If its certificate is self-signed, compare the fingerprint before you trust it, as with the [Linux app](../dap/README.md#install). Certificates that you installed in the settings of Android are accepted without a question.

## Build

Install the Android SDK with platform 37, NDK 29 and Java 21, and set `ANDROID_HOME` and `NDK_HOME`.

```bash
rustup target add aarch64-linux-android
make apk
```

The package is in `apps/apk/gen/android/app/build/outputs/apk/universal/release`.

`gen/android` is the Android project. Tauri made it once, and it is edited by hand since. The build must not change a committed file in it.

## Test

[`tests/trust.mjs`](tests/trust.mjs) starts two servers with self-signed certificates and drives the app in an emulator. It checks that nothing is sent before the person trusts a certificate, that both the page and its requests ask, and that a changed certificate is noticed. The Apps workflow runs it with the release build.

## Limits

- Security keys do not work in the WebView. Use another second factor or a browser.
- **Download As** in the document editor hands the file to the browser. **Download** in Inkspace saves it from the app.
- After you trust the certificate of the document server, the first press of the back button loads the document again.
- Tested in an emulator only.
