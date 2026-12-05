use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchState {
    Preparing,
    Staging,
    Applying,
    Completed,
    Compensating,
    NeedsAttention,
    Undone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationState {
    Planned,
    IntentRecorded,
    Applied,
    Compensated,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalOperation {
    pub operation_id: String,
    pub source_path: PathBuf,
    pub temporary_path: Option<PathBuf>,
    pub target_path: PathBuf,
    pub state: OperationState,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JournalBatch {
    pub batch_id: String,
    pub state: BatchState,
    pub operations: Vec<JournalOperation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JournalError {
    StorageUnavailable,
    BatchNotFound,
    InvalidTransition,
    CorruptRecord,
}

/// Persistence boundary for future transactional rename batches.
/// A repository implementation must commit intent before any filesystem step.
pub trait RenameJournal: Send + Sync {
    fn create_batch(&self, batch: JournalBatch) -> Result<(), JournalError>;
    fn record_operation(&self, batch_id: &str, operation: JournalOperation)
        -> Result<(), JournalError>;
    fn set_batch_state(&self, batch_id: &str, state: BatchState) -> Result<(), JournalError>;
    fn pending_batches(&self) -> Result<Vec<JournalBatch>, JournalError>;
    fn last_completed_batch(&self) -> Result<Option<JournalBatch>, JournalError>;
}
