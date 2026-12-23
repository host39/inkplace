//! What the Inkspace apps for Linux and Android share (`packages/native/README.md`): one window
//! that shows the web app of a server, and the certificates a person decided to trust.

mod address;
mod certificate;
mod commands;
mod files;
mod platform;
mod settings;
mod shell;

use tauri::{App, Builder, Manager, Runtime};

use crate::settings::SettingsFile;
use crate::shell::Shell;

pub use crate::shell::MAIN;

/// Adds the commands, the plugins and the window to an app.
pub fn configure<R: Runtime>(builder: Builder<R>) -> Builder<R> {
    #[cfg(target_os = "android")]
    let builder = builder.plugin(platform::init());
    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            commands::connect_page,
            commands::connect,
            commands::trust,
            commands::decline,
            commands::forget,
            commands::change_server,
            commands::save_file,
        ])
        .setup(set_up)
}

fn set_up<R: Runtime>(app: &mut App<R>) -> Result<(), Box<dyn std::error::Error>> {
    let folder = app.path().app_config_dir()?;
    app.manage(Shell::new(SettingsFile(folder.join("settings.json")))?);
    shell::open(app.handle())?;
    Ok(())
}
