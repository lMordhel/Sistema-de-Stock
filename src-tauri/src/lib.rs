// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

// Wire the workspace layers into the desktop binary. The domain (`stock-core`),
// persistence (`stock-storage`) and shared types (`stock-common`) crates will
// back the Tauri commands added in T2; re-exporting them here makes the
// layered architecture (S2) explicit in the scaffold.
pub use stock_common;
pub use stock_core;
pub use stock_storage;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
