use serde::Serialize;

use crate::filesystem::FileSystemError;
use crate::journal::JournalError;
use crate::settings::SettingsStoreError;

pub const COMMAND_ERROR_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    InvalidInput,
    NotFound,
    PermissionDenied,
    Conflict,
    Unsupported,
    UnsupportedVersion,
    StalePlan,
    Storage,
    Internal,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CommandError {
    pub schema_version: u32,
    pub code: ErrorCode,
    pub message: String,
    pub retryable: bool,
}

impl CommandError {
    pub fn new(code: ErrorCode, message: impl Into<String>, retryable: bool) -> Self {
        Self {
            schema_version: COMMAND_ERROR_SCHEMA_VERSION,
            code,
            message: message.into(),
            retryable,
        }
    }

    pub fn from_settings(error: SettingsStoreError) -> Self {
        match error {
            SettingsStoreError::UnsupportedVersion(version) => Self::new(
                ErrorCode::UnsupportedVersion,
                format!("设置文件版本 {version} 高于此版本应用支持的版本。原文件未被覆盖。"),
                false,
            ),
            SettingsStoreError::InvalidSettings => Self::new(
                ErrorCode::InvalidInput,
                "偏好设置包含不支持的值。",
                false,
            ),
            SettingsStoreError::Encoding => Self::new(
                ErrorCode::Storage,
                "无法编码偏好设置。",
                false,
            ),
            SettingsStoreError::Io(kind) if kind == std::io::ErrorKind::NotFound => Self::new(
                ErrorCode::NotFound,
                "偏好设置文件不存在。",
                false,
            ),
            SettingsStoreError::Io(kind) if kind == std::io::ErrorKind::PermissionDenied => {
                Self::new(ErrorCode::PermissionDenied, "无法访问应用偏好设置。", false)
            }
            SettingsStoreError::Io(_) => Self::new(
                ErrorCode::Storage,
                "读取或保存偏好设置失败。",
                true,
            ),
        }
    }
}

impl From<SettingsStoreError> for CommandError {
    fn from(error: SettingsStoreError) -> Self {
        Self::from_settings(error)
    }
}

impl From<FileSystemError> for CommandError {
    fn from(error: FileSystemError) -> Self {
        let (code, message, retryable) = match error {
            FileSystemError::NotFound => (ErrorCode::NotFound, "所选项目已不存在。", false),
            FileSystemError::PermissionDenied => {
                (ErrorCode::PermissionDenied, "没有读取所选项目的权限。", false)
            }
            FileSystemError::IsReparsePoint => (
                ErrorCode::Unsupported,
                "为保护目录边界，默认不跟随此重解析点。",
                false,
            ),
            FileSystemError::AlreadyExists => (ErrorCode::Conflict, "目标名称已被占用。", false),
            FileSystemError::InvalidName => (ErrorCode::InvalidInput, "文件名不符合Windows规则。", false),
            FileSystemError::Unsupported => (ErrorCode::Unsupported, "此文件系统操作暂不支持。", false),
            FileSystemError::Other => (ErrorCode::Internal, "读取文件系统信息失败。", true),
        };
        Self::new(code, message, retryable)
    }
}

impl From<JournalError> for CommandError {
    fn from(error: JournalError) -> Self {
        let (code, message, retryable) = match error {
            JournalError::StorageUnavailable => {
                (ErrorCode::Storage, "本地操作日志不可用。", true)
            }
            JournalError::BatchNotFound => (ErrorCode::NotFound, "操作批次不存在。", false),
            JournalError::InvalidTransition => {
                (ErrorCode::Conflict, "操作批次状态已变化，无法执行此操作。", false)
            }
            JournalError::CorruptRecord => {
                (ErrorCode::Storage, "操作日志记录无法安全读取。", false)
            }
        };
        Self::new(code, message, retryable)
    }
}

#[cfg(test)]
mod tests {
    use super::{CommandError, ErrorCode, COMMAND_ERROR_SCHEMA_VERSION};
    use crate::filesystem::FileSystemError;
    use crate::journal::JournalError;
    use crate::settings::SettingsStoreError;

    #[test]
    fn command_errors_use_stable_frontend_wire_names() {
        let error = CommandError::new(ErrorCode::StalePlan, "预览已过期。", true);
        let value = serde_json::to_value(error).expect("command error should serialize");

        assert_eq!(value["schemaVersion"], COMMAND_ERROR_SCHEMA_VERSION);
        assert_eq!(value["code"], "STALE_PLAN");
        assert_eq!(value["message"], "预览已过期。");
        assert_eq!(value["retryable"], true);
    }

    #[test]
    fn settings_errors_do_not_expose_local_paths() {
        let error = CommandError::from(SettingsStoreError::Io(
            std::io::ErrorKind::PermissionDenied,
        ));
        assert_eq!(error.code, ErrorCode::PermissionDenied);
        assert!(!error.message.contains(':'));
        assert!(!error.retryable);
    }

    #[test]
    fn filesystem_and_journal_errors_map_to_stable_public_codes() {
        let future_settings = CommandError::from(SettingsStoreError::UnsupportedVersion(999));
        assert_eq!(future_settings.code, ErrorCode::UnsupportedVersion);
        assert!(!future_settings.retryable);
        assert!(future_settings.message.contains("999"));

        let reparse = CommandError::from(FileSystemError::IsReparsePoint);
        assert_eq!(reparse.code, ErrorCode::Unsupported);
        assert!(!reparse.retryable);

        let occupied = CommandError::from(FileSystemError::AlreadyExists);
        assert_eq!(occupied.code, ErrorCode::Conflict);

        let pending = CommandError::from(JournalError::StorageUnavailable);
        assert_eq!(pending.code, ErrorCode::Storage);
        assert!(pending.retryable);

        let invalid_transition = CommandError::from(JournalError::InvalidTransition);
        assert_eq!(invalid_transition.code, ErrorCode::Conflict);
        assert!(!invalid_transition.message.contains(':'));
    }
}
