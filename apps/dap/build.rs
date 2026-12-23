fn main() {
    // Pages get each command by name (`packages/native/capabilities`).
    let commands = tauri_build::AppManifest::new().commands(&[
        "connect_page",
        "connect",
        "trust",
        "decline",
        "forget",
        "change_server",
        "save_file",
    ]);
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(commands)
            .capabilities_path_pattern("../../packages/native/capabilities/*.json"),
    )
    .expect("the Tauri build step runs");
}
