use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::domain::settings::{
    AppSettings, LanguagePreference, SettingsValidationError, SortOrder, ThemePreference,
    SETTINGS_SCHEMA_VERSION,
};

const MAX_SETTINGS_BYTES: u64 = 1024 * 1024;
const TEMP_FILE_ATTEMPTS: usize = 32;
pub const SETTINGS_LOAD_RESULT_SCHEMA_VERSION: u32 = 1;
static TEMP_FILE_COUNTER: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsStoreError {
    Io(io::ErrorKind),
    Encoding,
    InvalidSettings,
    UnsupportedVersion(u64),
}

impl From<io::Error> for SettingsStoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error.kind())
    }
}

impl From<SettingsValidationError> for SettingsStoreError {
    fn from(error: SettingsValidationError) -> Self {
        match error {
            SettingsValidationError::UnsupportedSchemaVersion(version)
                if version > SETTINGS_SCHEMA_VERSION =>
            {
                Self::UnsupportedVersion(u64::from(version))
            }
            SettingsValidationError::UnsupportedSchemaVersion(_)
            | SettingsValidationError::TooManyExtensions
            | SettingsValidationError::InvalidExtensionFilter => Self::InvalidSettings,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SettingsLoadDisposition {
    FirstRunDefaults,
    Loaded,
    MigratedFromV0,
    RecoveredDefaults,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SettingsLoadResult {
    pub schema_version: u32,
    pub settings: AppSettings,
    pub disposition: SettingsLoadDisposition,
}

#[derive(Debug, Clone)]
pub struct SettingsStore {
    path: PathBuf,
}

impl SettingsStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn load(&self) -> Result<SettingsLoadResult, SettingsStoreError> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(SettingsLoadResult {
                    schema_version: SETTINGS_LOAD_RESULT_SCHEMA_VERSION,
                    settings: AppSettings::default(),
                    disposition: SettingsLoadDisposition::FirstRunDefaults,
                });
            }
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        file.take(MAX_SETTINGS_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Ok(recovered_defaults());
        }
        let value: Value = match serde_json::from_slice(&bytes) {
            Ok(value) => value,
            Err(_) => return Ok(recovered_defaults()),
        };

        let Some(object) = value.as_object() else {
            return Ok(recovered_defaults());
        };

        let schema_version = object.get("schemaVersion").cloned();
        match schema_version {
            Some(Value::Number(number))
                if number.as_u64() == Some(u64::from(SETTINGS_SCHEMA_VERSION)) =>
            {
                let settings: AppSettings = match serde_json::from_value(value) {
                    Ok(settings) => settings,
                    Err(_) => return Ok(recovered_defaults()),
                };
                if settings.validate().is_err() {
                    return Ok(recovered_defaults());
                }
                Ok(SettingsLoadResult {
                    schema_version: SETTINGS_LOAD_RESULT_SCHEMA_VERSION,
                    settings,
                    disposition: SettingsLoadDisposition::Loaded,
                })
            }
            Some(Value::Number(number)) if number.as_u64() == Some(0) => self.migrate_v0(value),
            Some(Value::Number(number))
                if number.as_u64().is_some_and(|version| {
                    version > u64::from(SETTINGS_SCHEMA_VERSION)
                }) =>
            {
                Err(SettingsStoreError::UnsupportedVersion(
                    number.as_u64().expect("version was checked above"),
                ))
            }
            None => self.migrate_v0(value),
            _ => Ok(recovered_defaults()),
        }
    }

    pub fn save(&self, settings: &AppSettings) -> Result<(), SettingsStoreError> {
        settings.validate()?;
        let bytes = serde_json::to_vec_pretty(settings).map_err(|_| SettingsStoreError::Encoding)?;
        self.write_atomically(&bytes)
    }

    fn migrate_v0(&self, mut value: Value) -> Result<SettingsLoadResult, SettingsStoreError> {
        if let Some(object) = value.as_object_mut() {
            object.remove("schemaVersion");
        }
        let legacy: LegacySettingsV0 = match serde_json::from_value(value) {
            Ok(legacy) => legacy,
            Err(_) => return Ok(recovered_defaults()),
        };
        let settings = legacy.into_current();
        if settings.validate().is_err() {
            return Ok(recovered_defaults());
        }
        self.save(&settings)?;
        Ok(SettingsLoadResult {
            schema_version: SETTINGS_LOAD_RESULT_SCHEMA_VERSION,
            settings,
            disposition: SettingsLoadDisposition::MigratedFromV0,
        })
    }

    fn ensure_existing_version_supported(&self) -> Result<(), SettingsStoreError> {
        let file = match File::open(&self.path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        file.take(MAX_SETTINGS_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_SETTINGS_BYTES {
            return Ok(());
        }
        let value: Value = match serde_json::from_slice(&bytes) {
            Ok(value) => value,
            Err(_) => return Ok(()),
        };
        let Some(version) = value
            .as_object()
            .and_then(|object| object.get("schemaVersion"))
            .and_then(Value::as_u64)
        else {
            return Ok(());
        };
        if version > u64::from(SETTINGS_SCHEMA_VERSION) {
            return Err(SettingsStoreError::UnsupportedVersion(version));
        }
        Ok(())
    }

    fn write_atomically(&self, bytes: &[u8]) -> Result<(), SettingsStoreError> {
        let parent = self
            .path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        fs::create_dir_all(parent)?;

        let lock_path = self.path.with_extension("json.lock");
        let lock_file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(lock_path)?;
        lock_file.lock()?;

        for _ in 0..TEMP_FILE_ATTEMPTS {
            let counter = TEMP_FILE_COUNTER.fetch_add(1, Ordering::Relaxed);
            let temp_path = temporary_path(&self.path, counter);
            let mut file = match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp_path)
            {
                Ok(file) => file,
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.into()),
            };

            let write_result = file.write_all(bytes).and_then(|()| file.sync_all());
            drop(file);
            if let Err(error) = write_result {
                let _ = fs::remove_file(&temp_path);
                return Err(error.into());
            }

            if let Err(error) = self.ensure_existing_version_supported() {
                let _ = fs::remove_file(&temp_path);
                return Err(error);
            }
            if let Err(error) = replace_file(&temp_path, &self.path) {
                let _ = fs::remove_file(&temp_path);
                return Err(error.into());
            }
            return Ok(());
        }

        Err(SettingsStoreError::Io(io::ErrorKind::AlreadyExists))
    }
}

fn recovered_defaults() -> SettingsLoadResult {
    // Keep an invalid or future-version source file untouched. The caller can
    // explain the fallback and only overwrite it after an explicit save.
    SettingsLoadResult {
        schema_version: SETTINGS_LOAD_RESULT_SCHEMA_VERSION,
        settings: AppSettings::default(),
        disposition: SettingsLoadDisposition::RecoveredDefaults,
    }
}

fn temporary_path(destination: &Path, counter: u64) -> PathBuf {
    let parent = destination.parent().unwrap_or_else(|| Path::new("."));
    let name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("preferences.json");
    parent.join(format!(
        ".{name}.{}.{}.tmp",
        std::process::id(),
        counter
    ))
}

#[cfg(windows)]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x0000_0001;
    const MOVEFILE_WRITE_THROUGH: u32 = 0x0000_0008;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(
            existing_file_name: *const u16,
            new_file_name: *const u16,
            flags: u32,
        ) -> i32;
    }

    let source: Vec<u16> = source.as_os_str().encode_wide().chain(Some(0)).collect();
    let destination: Vec<u16> = destination.as_os_str().encode_wide().chain(Some(0)).collect();
    let succeeded = unsafe {
        MoveFileExW(
            source.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };

    if succeeded == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(windows))]
fn replace_file(source: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(source, destination)
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LegacySettingsV0 {
    theme: Option<ThemePreference>,
    language: Option<LanguagePreference>,
    confirm_before_rename: Option<bool>,
    recursive_import: Option<bool>,
    include_hidden: Option<bool>,
    sort_order: Option<SortOrder>,
    extension_filter: Option<Vec<String>>,
}

impl LegacySettingsV0 {
    fn into_current(self) -> AppSettings {
        let defaults = AppSettings::default();
        AppSettings {
            schema_version: SETTINGS_SCHEMA_VERSION,
            theme: self.theme.unwrap_or(defaults.theme),
            language: self.language.unwrap_or(defaults.language),
            confirm_before_rename: self
                .confirm_before_rename
                .unwrap_or(defaults.confirm_before_rename),
            recursive_import: self.recursive_import.unwrap_or(defaults.recursive_import),
            include_hidden: self.include_hidden.unwrap_or(defaults.include_hidden),
            sort_order: self.sort_order.unwrap_or(defaults.sort_order),
            extension_filter: self.extension_filter.unwrap_or(defaults.extension_filter),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use crate::domain::settings::{AppSettings, LanguagePreference, ThemePreference};

    use super::{
        SettingsLoadDisposition, SettingsStore, SettingsStoreError, SETTINGS_SCHEMA_VERSION,
    };

    static NEXT_DIRECTORY: AtomicU64 = AtomicU64::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let id = NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "renamedesk-settings-test-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("test directory should be created");
            Self(path)
        }

        fn settings_path(&self) -> PathBuf {
            self.0.join("preferences.json")
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn load_result_serializes_its_own_schema_and_disposition() {
        let directory = TestDirectory::new();
        let result = SettingsStore::new(directory.settings_path()).load().unwrap();
        let value = serde_json::to_value(result).expect("load result should serialize");

        assert_eq!(value["schemaVersion"], super::SETTINGS_LOAD_RESULT_SCHEMA_VERSION);
        assert_eq!(value["disposition"], "first-run-defaults");
        assert_eq!(value["settings"]["schemaVersion"], SETTINGS_SCHEMA_VERSION);
    }

    #[test]
    fn missing_file_uses_defaults_without_creating_a_file() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        let result = SettingsStore::new(path.clone()).load().unwrap();

        assert_eq!(result.schema_version, super::SETTINGS_LOAD_RESULT_SCHEMA_VERSION);
        assert_eq!(result.disposition, SettingsLoadDisposition::FirstRunDefaults);
        assert_eq!(result.settings, AppSettings::default());
        assert!(!path.exists());
    }

    #[test]
    fn save_replaces_existing_file_and_loads_saved_preferences() {
        let directory = TestDirectory::new();
        let store = SettingsStore::new(directory.settings_path());
        let settings = AppSettings {
            theme: ThemePreference::Dark,
            language: LanguagePreference::English,
            confirm_before_rename: true,
            extension_filter: vec!["jpg".to_owned(), "png".to_owned()],
            ..AppSettings::default()
        };

        store.save(&settings).unwrap();
        let updated = AppSettings {
            include_hidden: true,
            ..settings
        };
        store.save(&updated).unwrap();

        let loaded = store.load().unwrap();
        assert_eq!(loaded.disposition, SettingsLoadDisposition::Loaded);
        assert_eq!(loaded.settings, updated);
    }

    #[test]
    fn migrates_unversioned_settings_and_persists_the_current_schema() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        fs::write(
            &path,
            br#"{"schemaVersion":0,"theme":"dark","language":"english","includeHidden":true}"#,
        )
        .unwrap();

        let result = SettingsStore::new(path.clone()).load().unwrap();
        assert_eq!(result.disposition, SettingsLoadDisposition::MigratedFromV0);
        assert_eq!(result.settings.schema_version, SETTINGS_SCHEMA_VERSION);
        assert_eq!(result.settings.theme, ThemePreference::Dark);
        assert_eq!(result.settings.language, LanguagePreference::English);
        assert!(result.settings.include_hidden);

        let stored: serde_json::Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(stored["schemaVersion"], SETTINGS_SCHEMA_VERSION);
    }

    #[test]
    fn unknown_legacy_fields_recover_without_overwriting_the_source() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        let original = br#"{"theme":"dark","futurePreference":true}"#;
        fs::write(&path, original).unwrap();

        let result = SettingsStore::new(path.clone()).load().unwrap();
        assert_eq!(result.disposition, SettingsLoadDisposition::RecoveredDefaults);
        assert_eq!(result.settings, AppSettings::default());
        assert_eq!(fs::read(path).unwrap(), original);
    }

    #[test]
    fn malformed_file_uses_defaults_without_overwriting_the_source() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        let original = b"{ definitely not valid json";
        fs::write(&path, original).unwrap();

        let result = SettingsStore::new(path.clone()).load().unwrap();
        assert_eq!(result.disposition, SettingsLoadDisposition::RecoveredDefaults);
        assert_eq!(result.settings, AppSettings::default());
        assert_eq!(fs::read(path).unwrap(), original);
    }

    #[test]
    fn oversized_file_uses_defaults_without_replacing_the_source() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        let file = fs::File::create(&path).unwrap();
        file.set_len(super::MAX_SETTINGS_BYTES + 1).unwrap();
        drop(file);

        let result = SettingsStore::new(path.clone()).load().unwrap();
        assert_eq!(result.disposition, SettingsLoadDisposition::RecoveredDefaults);
        assert_eq!(result.settings, AppSettings::default());
        assert_eq!(fs::metadata(path).unwrap().len(), super::MAX_SETTINGS_BYTES + 1);
    }

    #[test]
    fn future_schema_is_reported_and_never_overwritten() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        let original = br#"{"schemaVersion":999,"theme":"dark"}"#;
        fs::write(&path, original).unwrap();

        let result = SettingsStore::new(path.clone()).load();
        assert_eq!(result, Err(SettingsStoreError::UnsupportedVersion(999)));
        assert_eq!(fs::read(path).unwrap(), original);
    }

    #[test]
    fn save_rejects_future_schema_without_overwriting_the_source() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        let original = br#"{"schemaVersion":999,"theme":"dark"}"#;
        fs::write(&path, original).unwrap();

        let result = SettingsStore::new(path.clone()).save(&AppSettings::default());
        assert_eq!(result, Err(SettingsStoreError::UnsupportedVersion(999)));
        assert_eq!(fs::read(path).unwrap(), original);
        assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 2);
    }

    #[test]
    fn invalid_values_are_rejected_before_persistence() {
        let directory = TestDirectory::new();
        let path = directory.settings_path();
        let settings = AppSettings {
            extension_filter: vec!["../outside".to_owned()],
            ..AppSettings::default()
        };

        assert_eq!(
            SettingsStore::new(path.clone()).save(&settings),
            Err(SettingsStoreError::InvalidSettings)
        );
        assert!(!path.exists());
    }
}
