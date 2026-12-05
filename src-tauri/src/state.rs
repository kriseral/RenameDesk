use std::path::PathBuf;

use crate::domain::settings::AppSettings;
use crate::settings::{SettingsLoadResult, SettingsStore, SettingsStoreError};

pub struct AppState {
    settings: SettingsStore,
}

impl AppState {
    pub fn new(app_data_directory: PathBuf) -> Self {
        Self {
            settings: SettingsStore::new(app_data_directory.join("preferences.json")),
        }
    }

    pub fn load_settings(&self) -> Result<SettingsLoadResult, SettingsStoreError> {
        self.settings.load()
    }

    pub fn save_settings(&self, settings: AppSettings) -> Result<AppSettings, SettingsStoreError> {
        self.settings.save(&settings)?;
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use crate::domain::settings::{AppSettings, ThemePreference};
    use crate::settings::SettingsLoadDisposition;

    use super::AppState;

    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "renamedesk-app-state-test-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("test app-config directory should be created");
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn app_state_scopes_preferences_to_the_tauri_app_config_directory() {
        let directory = TestDirectory::new();
        let state = AppState::new(directory.0.clone());

        let first_run = state.load_settings().unwrap();
        assert_eq!(first_run.disposition, SettingsLoadDisposition::FirstRunDefaults);
        assert!(!directory.0.join("preferences.json").exists());

        let settings = AppSettings {
            theme: ThemePreference::Dark,
            ..AppSettings::default()
        };
        state.save_settings(settings.clone()).unwrap();
        let loaded = state.load_settings().unwrap();

        assert_eq!(loaded.disposition, SettingsLoadDisposition::Loaded);
        assert_eq!(loaded.settings, settings);
        assert!(directory.0.join("preferences.json").is_file());
    }
}
