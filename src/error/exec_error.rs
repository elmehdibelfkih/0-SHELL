use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExecError {
    #[error("Command not found: {0}")]
    CommandNotFound(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Bad redirection: {0}")]
    BadRedirection(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    /// Raised by the `exit` builtin to terminate the shell with a given code.
    #[error("exit: {0}")]
    ExitShell(i32),
}
