//! Inkspace for Android (`apps/apk/README.md`).

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    inkspace_native::configure(tauri::Builder::default())
        .run(tauri::generate_context!())
        .expect("the app starts");
}
