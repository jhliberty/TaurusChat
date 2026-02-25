mod module_bindings;
mod spacetimedb_client;

use spacetimedb_client::*;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            stdb_connect,
            stdb_disconnect,
            stdb_is_connected,
            stdb_get_identity,
            stdb_get_users,
            stdb_get_online_users,
            stdb_get_messages,
            stdb_set_name,
            stdb_send_message,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
