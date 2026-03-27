use crate::error::exec_error::ExecError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ShellError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Command not found: {0}")]
    CommandNotFound(String),
    #[error("Execution error: {0}")]
    Exec(#[from] ExecError),
}
