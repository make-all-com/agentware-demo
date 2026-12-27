#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;

#[derive(Debug, Serialize)]
struct BackendConfig {
    base_url: &'static str,
    runtime: &'static str,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![backend_base_url, backend_config])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn backend_base_url() -> &'static str {
    "http://127.0.0.1:7331"
}

#[tauri::command]
fn backend_config() -> BackendConfig {
    BackendConfig {
        base_url: backend_base_url(),
        runtime: "tauri",
    }
}
