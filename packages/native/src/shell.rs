//! What the window shows: the connect page of the app, or the web app of the server.

use std::sync::{Mutex, MutexGuard, PoisonError};
use std::{io, mem};

use serde::Serialize;
use tauri::ipc::CapabilityBuilder;
use tauri::webview::{NewWindowResponse, PageLoadEvent};
use tauri::{AppHandle, Manager, Runtime, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

use crate::address;
use crate::certificate::{Details, Refused, Trusted, details};
use crate::platform;
use crate::settings::{Settings, SettingsFile};

/// The label of the only window.
pub const MAIN: &str = "main";

/// Where the connect page of the app is.
const CONNECT_PAGE: &str = if cfg!(target_os = "android") {
    "http://tauri.localhost/"
} else {
    "tauri://localhost/"
};

const NAME: &str = "\"Inkspace\"";
const STILL_CONNECTING: &str = "null";

/// Reads the name in the page of a server, which tells Inkspace from anything else at an address.
/// Android can report a page as loaded while the window still shows the connect page.
fn read_name() -> String {
    format!(
        "location.href.startsWith('{CONNECT_PAGE}') ? null \
         : document.querySelector('meta[name=\"application-name\"]')?.content ?? ''"
    )
}

#[derive(Debug, thiserror::Error)]
pub enum ShellError {
    #[error("the settings of the app cannot be stored: {0}")]
    Settings(#[from] io::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}

/// Why the window shows the connect page.
#[derive(Default)]
enum Reason {
    /// The app started.
    #[default]
    Start,
    /// The person asked for it.
    Asked,
    /// The server is something else.
    NotInkspace,
    Refused(Refused),
}

#[derive(Default)]
struct Visit {
    reason: Reason,
    /// The server that the window may show, before it is known to be Inkspace.
    server: Option<Url>,
    /// Set once the server answered as Inkspace.
    is_open: bool,
    /// The last page of the server.
    page: Option<Url>,
    /// Hosts that the server uses and the person did not trust. They are not asked about again.
    declined: Vec<String>,
    /// Servers that may already call the app.
    granted: Vec<Url>,
}

impl Visit {
    /// Whether a page belongs to the server.
    fn is_server(&self, page: &Url) -> bool {
        self.server
            .as_ref()
            .is_some_and(|server| server.origin() == page.origin())
    }
}

/// What the connect page shows.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectPage {
    server: Option<Url>,
    /// Goes to the server without a question.
    connects: bool,
    problem: Option<String>,
    refused: Option<RefusedPage>,
    trusted: Vec<Details>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RefusedPage {
    #[serde(flatten)]
    details: Details,
    /// The server itself, and not something that its web app uses.
    is_server: bool,
    /// The person trusted another certificate of this host before.
    is_changed: bool,
}

pub struct Shell {
    file: SettingsFile,
    settings: Mutex<Settings>,
    visit: Mutex<Visit>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shell {
    pub fn new(file: SettingsFile) -> Result<Self, ShellError> {
        let settings = file.read()?;
        Ok(Self {
            file,
            settings: Mutex::new(settings),
            visit: Mutex::default(),
        })
    }

    pub fn trusted(&self) -> Vec<Trusted> {
        lock(&self.settings).trusted.clone()
    }

    pub fn connect_page(&self) -> ConnectPage {
        let settings = lock(&self.settings);
        let visit = lock(&self.visit);
        let server = visit.server.clone().or_else(|| settings.server.clone());
        let refused = match &visit.reason {
            Reason::Refused(refused) => details(&refused.host, &refused.certificate),
            _ => None,
        };
        ConnectPage {
            connects: matches!(visit.reason, Reason::Start) && server.is_some(),
            problem: matches!(visit.reason, Reason::NotInkspace)
                .then(|| "This address does not answer as Inkspace.".to_owned()),
            refused: refused.map(|details| RefusedPage {
                is_server: server
                    .as_ref()
                    .is_some_and(|server| address::host(server) == details.host),
                is_changed: settings.knows(&details.host),
                details,
            }),
            trusted: settings
                .trusted
                .iter()
                .filter_map(Trusted::details)
                .collect(),
            server,
        }
    }

    /// Lets the window go to a server.
    pub fn visit(&self, server: Url) {
        let mut visit = lock(&self.visit);
        visit.reason = Reason::Start;
        visit.is_open = false;
        visit.page = None;
        visit.declined.clear();
        visit.server = Some(server);
    }

    /// Trusts the certificate that was just refused. Returns where to go on.
    pub fn trust(&self) -> Result<Option<Url>, ShellError> {
        let mut visit = lock(&self.visit);
        let Reason::Refused(refused) = &visit.reason else {
            return Ok(None);
        };
        let is_valid = details(&refused.host, &refused.certificate)
            .is_some_and(|details| !details.is_out_of_date);
        if !is_valid {
            return Ok(None);
        }
        self.change(|settings| settings.trust(refused.trusted()))?;
        visit.reason = Reason::Start;
        visit.is_open = false;
        Ok(visit.page.clone().or_else(|| visit.server.clone()))
    }

    /// Leaves the refused certificate alone. Returns where to go on when the server itself works,
    /// and only something it uses was refused.
    pub fn decline(&self) -> Option<Url> {
        let mut visit = lock(&self.visit);
        let Reason::Refused(refused) = mem::replace(&mut visit.reason, Reason::Asked) else {
            return None;
        };
        let server = visit.server.clone()?;
        if address::host(&server) == refused.host {
            return None;
        }
        visit.declined.push(refused.host);
        visit.is_open = false;
        Some(server)
    }

    pub fn forget(&self, host: &str) -> Result<(), ShellError> {
        self.change(|settings| settings.forget(host))
    }

    fn change(&self, change: impl FnOnce(&mut Settings)) -> Result<(), ShellError> {
        let mut settings = lock(&self.settings);
        let mut next = settings.clone();
        change(&mut next);
        self.file.write(&next)?;
        *settings = next;
        Ok(())
    }

    /// Whether a refused certificate should bring up the connect page. Requests of a page that
    /// already works only fail, because leaving it could lose what the person writes.
    fn refuse(&self, url: &Url, certificate: Vec<u8>, page: Option<Url>) -> bool {
        let refused = Refused::new(url, certificate);
        let mut visit = lock(&self.visit);
        let Some(server) = &visit.server else {
            return false;
        };
        let is_server = address::host(server) == refused.host;
        let is_request = page.as_ref() != Some(url);
        if matches!(visit.reason, Reason::Refused(_))
            || visit.declined.contains(&refused.host)
            || (is_server && visit.is_open && is_request)
        {
            return false;
        }
        if let Some(page) = page.filter(|page| visit.is_server(page)) {
            visit.page = Some(page);
        }
        visit.reason = Reason::Refused(refused);
        true
    }

    fn show(&self, reason: Reason) {
        lock(&self.visit).reason = reason;
    }
}

/// Opens the window with the connect page, which goes on to the server by itself.
pub fn open<R: Runtime>(app: &AppHandle<R>) -> Result<(), ShellError> {
    let loaded = app.clone();
    let opened = app.clone();
    let window = WebviewWindowBuilder::new(app, MAIN, WebviewUrl::default())
        .on_page_load(move |window, payload| match payload.event() {
            PageLoadEvent::Started => started(&loaded, &window, payload.url()),
            PageLoadEvent::Finished => finished(&loaded, &window, payload.url()),
        })
        .on_new_window(move |url, _| {
            open_outside(&opened, &url);
            NewWindowResponse::Deny
        });
    #[cfg(target_os = "linux")]
    let window = window
        .title("Inkspace")
        .inner_size(1200.0, 800.0)
        .min_inner_size(360.0, 480.0);
    let window = window.build()?;
    platform::watch(&window)?;
    platform::trust(&window, app.state::<Shell>().trusted())?;
    Ok(())
}

/// The system browser shows every other page. A failure leaves the link unopened.
fn open_outside<R: Runtime>(app: &AppHandle<R>, url: &Url) {
    if matches!(url.scheme(), "http" | "https") {
        let _ = app.opener().open_url(url.as_str(), None::<&str>);
    }
}

fn is_connect_page(url: &Url) -> bool {
    url.as_str().starts_with(CONNECT_PAGE)
}

/// Keeps the window at the server, because it shows no address.
fn started<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>, url: &Url) {
    if is_connect_page(url) || !matches!(url.scheme(), "http" | "https") {
        return;
    }
    let shell = app.state::<Shell>();
    let back = {
        let mut visit = lock(&shell.visit);
        if visit.is_server(url) {
            visit.page = Some(url.clone());
            return;
        }
        visit.page.clone()
    };
    open_outside(app, url);
    match back {
        Some(page) => {
            let _ = window.navigate(page);
        }
        None => show_connect_page(app, Reason::NotInkspace),
    }
}

/// Asks a page of the server for its name, once.
fn finished<R: Runtime>(app: &AppHandle<R>, window: &WebviewWindow<R>, url: &Url) {
    let shell = app.state::<Shell>();
    let is_new = {
        let visit = lock(&shell.visit);
        !visit.is_open && !matches!(visit.reason, Reason::Refused(_)) && visit.is_server(url)
    };
    if !is_new {
        return;
    }
    let app = app.clone();
    let url = url.clone();
    let _ = window.eval_with_callback(read_name(), move |name| {
        if name == STILL_CONNECTING {
            return;
        }
        if name == NAME {
            // A page that cannot call the app still works, without saving files.
            let _ = welcome(&app, &url);
        } else if !matches!(lock(&app.state::<Shell>().visit).reason, Reason::Refused(_)) {
            show_connect_page(&app, Reason::NotInkspace);
        }
    });
}

/// Remembers the server and lets its pages call the few commands they need.
fn welcome<R: Runtime>(app: &AppHandle<R>, page: &Url) -> Result<(), ShellError> {
    let shell = app.state::<Shell>();
    let server = {
        let mut visit = lock(&shell.visit);
        // The person may have gone elsewhere since the page answered.
        let Some(server) = visit.server.clone().filter(|_| visit.is_server(page)) else {
            return Ok(());
        };
        visit.is_open = true;
        server
    };
    shell.change(|settings| settings.server = Some(server.clone()))?;
    let is_granted = lock(&shell.visit).granted.contains(&server);
    if !is_granted {
        app.add_capability(
            CapabilityBuilder::new(format!("server-{}", address::host(&server)))
                .local(false)
                .remote(format!("{server}*"))
                .window(MAIN)
                .permission("allow-save-file")
                .permission("allow-change-server")
                // Links that ask for a new tab open in the browser of the system.
                .permission("opener:allow-open-url")
                .permission("opener:allow-default-urls"),
        )?;
        lock(&shell.visit).granted.push(server);
    }
    Ok(())
}

fn show_connect_page<R: Runtime>(app: &AppHandle<R>, reason: Reason) {
    app.state::<Shell>().show(reason);
    go_to_connect_page(app);
}

fn go_to_connect_page<R: Runtime>(app: &AppHandle<R>) {
    if let (Some(window), Ok(page)) = (app.get_webview_window(MAIN), Url::parse(CONNECT_PAGE)) {
        let _ = window.navigate(page);
    }
}

/// Shows the connect page because the person wants another server.
pub fn ask<R: Runtime>(app: &AppHandle<R>) {
    show_connect_page(app, Reason::Asked);
}

/// The web view did not accept a certificate. The platforms call this.
pub fn refused<R: Runtime>(app: &AppHandle<R>, url: &Url, certificate: Vec<u8>) {
    // The web app changes its address without loading a page.
    let page = app
        .get_webview_window(MAIN)
        .and_then(|window| window.url().ok());
    let shell = app.state::<Shell>();
    if shell.refuse(url, certificate, page) {
        go_to_connect_page(app);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::certificate::tests::certificate;

    fn shell(folder: &tempfile::TempDir) -> Shell {
        Shell::new(SettingsFile(folder.path().join("settings.json"))).expect("a shell")
    }

    fn url(address: &str) -> Url {
        Url::parse(address).expect("an address")
    }

    fn refuse(shell: &Shell, address: &str, year: i32) -> bool {
        shell.refuse(&url(address), certificate(year), None)
    }

    #[test]
    fn asks_once_and_goes_on_after_trust() {
        let folder = tempfile::tempdir().expect("a folder");
        let shell = shell(&folder);
        assert!(!refuse(&shell, "https://a.lan", 2099), "no server yet");
        shell.visit(url("https://a.lan"));
        assert!(refuse(&shell, "https://a.lan", 2099));
        assert!(!refuse(&shell, "https://a.lan", 2099));
        let page = shell.connect_page();
        assert!(!page.connects);
        assert!(!page.refused.expect("a certificate").is_changed);
        assert_eq!(shell.trust().expect("stored"), Some(url("https://a.lan")));
        assert_eq!(shell.trusted().len(), 1);
        assert_eq!(shell.trust().expect("nothing to do"), None);
    }

    #[test]
    fn says_when_a_certificate_changed() {
        let folder = tempfile::tempdir().expect("a folder");
        let shell = shell(&folder);
        shell.visit(url("https://a.lan"));
        refuse(&shell, "https://a.lan", 2099);
        shell.trust().expect("stored");
        refuse(&shell, "https://a.lan", 2098);
        assert!(
            shell
                .connect_page()
                .refused
                .expect("a certificate")
                .is_changed
        );
    }

    #[test]
    fn never_trusts_a_certificate_that_ended() {
        let folder = tempfile::tempdir().expect("a folder");
        let shell = shell(&folder);
        shell.visit(url("https://a.lan"));
        refuse(&shell, "https://a.lan", 2021);
        assert_eq!(shell.trust().expect("refused"), None);
        assert!(shell.trusted().is_empty());
    }

    #[test]
    fn stays_at_a_page_that_works() {
        let folder = tempfile::tempdir().expect("a folder");
        let shell = shell(&folder);
        shell.visit(url("https://a.lan"));
        lock(&shell.visit).is_open = true;
        assert!(!refuse(&shell, "https://a.lan", 2099));
        let page = url("https://a.lan/edit?file=1");
        assert!(shell.refuse(
            &url("https://editor.lan"),
            certificate(2099),
            Some(page.clone())
        ));
        assert_eq!(shell.trust().expect("stored"), Some(page));
        assert!(refuse(&shell, "https://other.lan", 2099));
        assert_eq!(shell.decline(), Some(url("https://a.lan")));
        assert!(!refuse(&shell, "https://other.lan", 2099), "asked before");
        let server = Some(url("https://a.lan"));
        assert!(
            shell.refuse(&url("https://a.lan"), certificate(2098), server),
            "the page itself"
        );
    }

    #[test]
    fn stays_at_the_form_when_the_server_is_not_trusted() {
        let folder = tempfile::tempdir().expect("a folder");
        let shell = shell(&folder);
        shell.visit(url("https://a.lan"));
        refuse(&shell, "https://a.lan", 2099);
        assert_eq!(shell.decline(), None);
        assert!(!shell.connect_page().connects);
    }
}
