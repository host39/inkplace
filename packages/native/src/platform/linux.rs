//! WebKitGTK.

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use gio::prelude::TlsCertificateExt;
use tauri::{AppHandle, Manager, Runtime, Url, WebviewWindow};
use webkit2gtk::{WebContextExt, WebResourceExt, WebViewExt};

use crate::certificate::Trusted;
use crate::shell;

/// Reports refused certificates of pages, and of the frames and requests in them.
pub fn watch<R: Runtime>(window: &WebviewWindow<R>) -> tauri::Result<()> {
    let app = window.app_handle().clone();
    window.with_webview(move |webview| {
        let view = webview.inner();
        let of_pages = app.clone();
        view.connect_load_failed_with_tls_errors(move |_, uri, certificate, _| {
            report(&of_pages, uri, certificate);
            // The connect page takes the place of the error page.
            true
        });
        view.connect_resource_load_started(move |_, resource, _| {
            let app = app.clone();
            resource.connect_failed_with_tls_errors(move |resource, certificate, _| {
                if let Some(uri) = resource.uri() {
                    report(&app, &uri, certificate);
                }
            });
        });
    })
}

fn report<R: Runtime>(app: &AppHandle<R>, uri: &str, certificate: &gio::TlsCertificate) {
    if let (Ok(url), Some(bytes)) = (Url::parse(uri), certificate.certificate()) {
        shell::refused(app, &url, bytes.to_vec());
    }
}

/// WebKitGTK then accepts exactly these certificates, each for its host.
pub fn trust<R: Runtime>(window: &WebviewWindow<R>, trusted: Vec<Trusted>) -> tauri::Result<()> {
    window.with_webview(move |webview| {
        let Some(context) = webview.inner().context() else {
            return;
        };
        for known in trusted {
            let is_current = known
                .details()
                .is_some_and(|details| !details.is_out_of_date);
            // An address has its port after the host, which WebKitGTK does not take.
            let url = Url::parse(&format!("https://{}", known.host)).ok();
            let host = url.as_ref().and_then(Url::host_str);
            if let (true, Some(host), Some(certificate)) = (is_current, host, read(&known)) {
                context.allow_tls_certificate_for_host(&certificate, host);
            }
        }
    })
}

fn read(known: &Trusted) -> Option<gio::TlsCertificate> {
    let encoded = STANDARD.encode(known.bytes()?);
    let pem = format!("-----BEGIN CERTIFICATE-----\n{encoded}\n-----END CERTIFICATE-----\n");
    gio::TlsCertificate::from_pem(&pem).ok()
}

/// WebKitGTK cannot take back a certificate while it runs, so the app starts again.
pub fn forget<R: Runtime>(window: &WebviewWindow<R>, _left: Vec<Trusted>) -> tauri::Result<()> {
    window.app_handle().request_restart();
    Ok(())
}
