use serde::{Deserialize, Serialize};

pub const SETTINGS_SCHEMA_VERSION: u32 = 1;
const MAX_EXTENSION_FILTERS: usize = 64;
const MAX_FILTER_LENGTH: usize = 32;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AppSettings {
    pub schema_version: u32,
    pub theme: ThemePreference,
    pub language: LanguagePreference,
    pub confirm_before_rename: bool,
    pub recursive_import: bool,
    pub include_hidden: bool,
    pub sort_order: SortOrder,
    pub extension_filter: Vec<String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema_version: SETTINGS_SCHEMA_VERSION,
            theme: ThemePreference::System,
            language: LanguagePreference::System,
            confirm_before_rename: false,
            recursive_import: true,
            include_hidden: false,
            sort_order: SortOrder::DirectoryThenName,
            extension_filter: Vec::new(),
        }
    }
}

impl AppSettings {
    pub fn validate(&self) -> Result<(), SettingsValidationError> {
        if self.schema_version != SETTINGS_SCHEMA_VERSION {
            return Err(SettingsValidationError::UnsupportedSchemaVersion(
                self.schema_version,
            ));
        }
        if self.extension_filter.len() > MAX_EXTENSION_FILTERS {
            return Err(SettingsValidationError::TooManyExtensions);
        }
        if self.extension_filter.iter().any(|extension| {
            extension.is_empty()
                || extension.len() > MAX_FILTER_LENGTH
                || extension.chars().any(|character| {
                    character.is_control() || matches!(character, '/' | '\\' | ',' | ';')
                })
        }) {
            return Err(SettingsValidationError::InvalidExtensionFilter);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePreference {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum LanguagePreference {
    System,
    ChineseSimplified,
    English,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SortOrder {
    DirectoryThenName,
    Name,
    ModifiedTime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsValidationError {
    UnsupportedSchemaVersion(u32),
    TooManyExtensions,
    InvalidExtensionFilter,
}

#[cfg(test)]
mod tests {
    use super::{
        AppSettings, LanguagePreference, SettingsValidationError, SortOrder, ThemePreference,
        SETTINGS_SCHEMA_VERSION,
    };

    #[test]
    fn defaults_have_a_stable_schema_and_safe_import_options() {
        let settings = AppSettings::default();
        assert_eq!(settings.schema_version, SETTINGS_SCHEMA_VERSION);
        assert_eq!(settings.theme, ThemePreference::System);
        assert_eq!(settings.language, LanguagePreference::System);
        assert!(settings.recursive_import);
        assert!(!settings.include_hidden);
        assert_eq!(settings.sort_order, SortOrder::DirectoryThenName);
        assert!(settings.extension_filter.is_empty());
    }

    #[test]
    fn settings_dto_uses_camel_case_properties_and_stable_enum_values() {
        let settings = AppSettings {
            theme: ThemePreference::Dark,
            language: LanguagePreference::ChineseSimplified,
            ..AppSettings::default()
        };
        let value = serde_json::to_value(settings).expect("settings should serialize");

        assert_eq!(value["schemaVersion"], SETTINGS_SCHEMA_VERSION);
        assert_eq!(value["confirmBeforeRename"], false);
        assert_eq!(value["recursiveImport"], true);
        assert_eq!(value["theme"], "dark");
        assert_eq!(value["language"], "chinese-simplified");
    }

    #[test]
    fn rejects_bad_extension_filter_values_without_sanitizing() {
        let invalid = AppSettings {
            extension_filter: vec!["../outside".to_owned()],
            ..AppSettings::default()
        };
        assert_eq!(
            invalid.validate(),
            Err(SettingsValidationError::InvalidExtensionFilter)
        );

        let valid = AppSettings {
            extension_filter: vec!["jpg".to_owned()],
            ..AppSettings::default()
        };
        assert_eq!(valid.validate(), Ok(()));
    }
}
