use std::ffi::OsString;
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    ReparsePoint,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScanOptions {
    pub recursive: bool,
    pub include_hidden: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryMetadata {
    pub name: OsString,
    pub kind: EntryKind,
    pub is_hidden: bool,
    pub is_reparse_point: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSystemError {
    NotFound,
    PermissionDenied,
    IsReparsePoint,
    AlreadyExists,
    InvalidName,
    Unsupported,
    Other,
}

/// Narrow seam for read-only Windows filesystem inspection.
/// Implementations must not traverse a reparse-point target implicitly.
pub trait FileSystemReader: Send + Sync {
    fn inspect(&self, path: &Path) -> Result<EntryMetadata, FileSystemError>;
    fn enumerate_children(
        &self,
        directory: &Path,
        options: ScanOptions,
    ) -> Result<Vec<EntryMetadata>, FileSystemError>;
}
