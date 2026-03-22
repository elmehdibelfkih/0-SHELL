use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExecError {
    #[error("Command not found: {0}")]
    CommandNotFound(String),
}
