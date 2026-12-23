//! Android's WebView. `Certificates.kt` in `apps/apk` answers for it.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::{Deserialize, Serialize};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime, Url, WebviewWindow};

use crate::certificate::Trusted;
use crate::shell;

struct Certificates<R: Runtime>(PluginHandle<R>);

#[derive(Serialize)]
struct Watch {
    refused: Channel,
}

#[derive(Serialize)]
struct Trust {
    trusted: Vec<Trusted>,
}

#[derive(Deserialize)]
struct Report {
    url: Url,
    certificate: String,
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("certificates")
        .setup(|app, api| {
            let plugin =
                api.register_android_plugin("com.host39.inkspace", "CertificatesPlugin")?;
            app.manage(Certificates(plugin));
            Ok(())
        })
        .build()
}

pub fn watch<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    let app = window.app_handle().clone();
    let refused = Channel::new(move |body| {
        report(&app, &body);
        Ok(())
    });
    call(window, "watch", Watch { refused })
}

fn report<R: Runtime>(app: &AppHandle<R>, body: &InvokeResponseBody) {
    let InvokeResponseBody::Json(json) = body else {
        return;
    };
    let Ok(report) = serde_json::from_str::<Report>(json) else {
        return;
    };
    if let Ok(certificate) = STANDARD.decode(report.certificate) {
        let app = app.clone();
        // This is the thread of the WebView, which has to answer for its address meanwhile.
        tauri::async_runtime::spawn_blocking(move || {
            shell::refused(&app, &report.url, certificate);
        });
    }
}

pub fn trust<R: Runtime>(window: &WebviewWindow<R>, trusted: Vec<Trusted>) -> tauri::Result<()> {
    call(window, "trust", Trust { trusted })
}

/// The WebView forgets its earlier answers with every new list.
pub fn forget<R: Runtime>(window: &WebviewWindow<R>, left: Vec<Trusted>) -> tauri::Result<()> {
    trust(window, left)
}

fn call<R: Runtime>(
    window: &WebviewWindow<R>,
    command: &str,
    payload: impl Serialize,
) -> tauri::Result<()> {
    let certificates = window.state::<Certificates<R>>();
    certificates
        .0
        .run_mobile_plugin::<()>(command, payload)
        .map_err(Into::into)
}
