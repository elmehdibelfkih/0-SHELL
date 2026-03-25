use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("Unexpected token: {0}")]
    UnexpectedToken(String),
    #[error("Invalid redirection: expected a word after redirect operator")]
    InvalidRedirection,
    #[error("Unclosed subshell: missing closing ')'")]
    UnclosedSubshell,
    #[error("Unexpected end of input")]
    UnexpectedEof,
}
