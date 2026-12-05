mod commands;
pub mod domain;
pub mod errors;
pub mod filesystem;
pub mod journal;
pub mod settings;
mod state;

use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let app_data_directory = app.path().app_config_dir()?;
            app.manage(state::AppState::new(app_data_directory));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_info,
            commands::get_settings,
            commands::save_settings
        ])
        .run(tauri::generate_context!())
        .expect("failed to run RenameDesk desktop application");
}
