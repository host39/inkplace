//! What pages may ask of the app. The connect page gets the first five, and the web app of the
//! connected server the last two (`capabilities/`, `shell::welcome`).

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use tauri::{AppHandle, Runtime, State, Url, WebviewWindow};

use crate::shell::{self, ConnectPage, Shell};
use crate::{address, files, platform};

#[tauri::command]
pub fn connect_page(shell: State<'_, Shell>) -> ConnectPage {
    shell.connect_page()
}

/// Checks an address and returns where the page should go.
#[tauri::command]
pub async fn connect(shell: State<'_, Shell>, address: String) -> Result<Url, String> {
    let server = address::parse(&address)?;
    let reached = server.clone();
    tauri::async_runtime::spawn_blocking(move || address::reach(&reached))
        .await
        .map_err(|error| error.to_string())??;
    shell.visit(server.clone());
    Ok(server)
}

#[tauri::command]
pub fn trust<R: Runtime>(
    window: WebviewWindow<R>,
    shell: State<'_, Shell>,
) -> Result<Option<Url>, String> {
    let next = shell.trust().map_err(|error| error.to_string())?;
    platform::trust(&window, shell.trusted()).map_err(|error| error.to_string())?;
    Ok(next)
}

#[tauri::command]
pub fn decline(shell: State<'_, Shell>) -> Option<Url> {
    shell.decline()
}

#[tauri::command]
pub fn forget<R: Runtime>(
    window: WebviewWindow<R>,
    shell: State<'_, Shell>,
    host: String,
) -> Result<(), String> {
    shell.forget(&host).map_err(|error| error.to_string())?;
    platform::forget(&window, shell.trusted()).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn change_server<R: Runtime>(app: AppHandle<R>) {
    shell::ask(&app);
}

/// Asks where to save a file (Base64) and writes it there. `false` when the person cancelled.
#[tauri::command]
pub async fn save_file<R: Runtime>(
    app: AppHandle<R>,
    name: String,
    content: String,
) -> Result<bool, String> {
    let content = STANDARD
        .decode(content)
        .map_err(|error| error.to_string())?;
    // The dialog waits for the person, so it stays off the threads of the async runtime.
    tauri::async_runtime::spawn_blocking(move || files::save(&app, &name, &content))
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())
}
