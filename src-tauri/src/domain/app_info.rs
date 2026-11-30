use serde::Serialize;

const APP_NAME: &str = "RenameDesk";
const WINDOWS_TARGET: &str = "x86_64-pc-windows-msvc";
const DTO_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub schema_version: u32,
    pub app_name: &'static str,
    pub version: &'static str,
    pub target: &'static str,
}

pub fn current_app_info() -> AppInfo {
    AppInfo {
        schema_version: DTO_SCHEMA_VERSION,
        app_name: APP_NAME,
        version: env!("CARGO_PKG_VERSION"),
        target: WINDOWS_TARGET,
    }
}

#[cfg(test)]
mod tests {
    use super::{current_app_info, APP_NAME, DTO_SCHEMA_VERSION, WINDOWS_TARGET};

    #[test]
    fn app_info_identifies_the_windows_product() {
        let info = current_app_info();
        assert_eq!(info.schema_version, DTO_SCHEMA_VERSION);
        assert_eq!(info.app_name, APP_NAME);
        assert_eq!(info.target, WINDOWS_TARGET);
        assert!(!info.version.is_empty());
    }

    #[test]
    fn app_info_serializes_with_frontend_field_names() {
        let value = serde_json::to_value(current_app_info()).expect("AppInfo should serialize");
        assert_eq!(value["schemaVersion"], DTO_SCHEMA_VERSION);
        assert_eq!(value["appName"], APP_NAME);
        assert_eq!(value["target"], WINDOWS_TARGET);
        assert!(value.get("app_name").is_none());
    }
}
