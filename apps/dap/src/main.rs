//! Inkspace for Linux (`apps/dap/README.md`).

use tauri::Manager;

fn main() {
    // A second start brings up the window of the first one.
    let builder = tauri::Builder::default().plugin(tauri_plugin_single_instance::init(
        |app, _arguments, _folder| {
            if let Some(window) = app.get_webview_window(inkspace_native::MAIN) {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        },
    ));
    inkspace_native::configure(builder)
        .run(tauri::generate_context!())
        .expect("the app starts");
}
