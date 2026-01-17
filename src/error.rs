use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum GitSummaryError {
    #[error("Invalid duration format: {0}")]
    InvalidDuration(String),

    #[error("Directory not found: {0}")]
    DirectoryNotFound(PathBuf),

    #[error("Git command failed: {0}")]
    GitError(String),

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
