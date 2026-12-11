use thiserror::Error;

pub type CoreResult<T> = Result<T, CoreError>;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum CoreError {
    #[error("Invalid executable name '{input}': {reason}")]
    InvalidExecutableName { input: String, reason: &'static str },

    #[error("Administrator privileges are required to modify HKLM Image File Execution Options")]
    AccessDenied,

    #[error("No priority rule found for '{0}'")]
    NotFound(String),

    #[error("Windows Registry error: {0}")]
    Registry(String),

    #[error("Failed to inspect running processes: {0}")]
    ProcessInspection(String),

    #[error("Failed to relaunch with Administrator privileges: {0}")]
    ElevationFailed(String),
}
