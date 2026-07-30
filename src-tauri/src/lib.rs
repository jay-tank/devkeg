mod model;
mod runner;
mod osinfo;
mod registry;
mod detect;
mod commands;
mod adapter;
mod mise;
mod distro;
mod operations;
mod envsafe;
mod envmanifest;
mod profiles;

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
            crate::commands::list_tools,
            crate::commands::check_update,
            crate::commands::install_tool,
            crate::commands::update_tool,
            crate::commands::uninstall_tool,
            crate::commands::refresh_tool,
            crate::commands::preview_env,
            crate::commands::export_env,
            crate::commands::import_env,
            crate::commands::list_profiles,
            crate::commands::install_profile,
            crate::commands::bulk_action
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
