use crate::domain::app_info::{current_app_info, AppInfo};

#[tauri::command]
pub fn get_app_info() -> AppInfo {
    current_app_info()
}
