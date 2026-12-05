use tauri::State;

use crate::domain::app_info::{current_app_info, AppInfo};
use crate::domain::settings::AppSettings;
use crate::errors::CommandError;
use crate::settings::SettingsLoadResult;
use crate::state::AppState;

#[tauri::command]
pub fn get_app_info() -> Result<AppInfo, CommandError> {
    Ok(current_app_info())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<SettingsLoadResult, CommandError> {
    state.load_settings().map_err(CommandError::from)
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, AppState>,
    settings: serde_json::Value,
) -> Result<AppSettings, CommandError> {
    let settings = serde_json::from_value(settings).map_err(|_| {
        CommandError::new(
            crate::errors::ErrorCode::InvalidInput,
            "偏好设置格式无效。",
            false,
        )
    })?;
    state.save_settings(settings).map_err(CommandError::from)
}
