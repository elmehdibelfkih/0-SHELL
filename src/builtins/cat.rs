use crate::error::ShellError;
use std::fs;
use std::io::{self, Write};

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::MissingArgument);
    }
    for path in &args {
        let content = fs::read_to_string(path).map_err(|e| error_kind(e, path.clone()))?;
        io::stdout().write_all(content.as_bytes()).map_err(|e| ShellError::IoError(e.to_string()))?;
    }
    Ok(())
}

fn error_kind(e: std::io::Error, path: String) -> ShellError {
    match e.kind() {
        std::io::ErrorKind::NotFound         => ShellError::NotFound(path),
        std::io::ErrorKind::PermissionDenied => ShellError::PermissionDenied(path),
        std::io::ErrorKind::InvalidData      => ShellError::InvalidArgument(path),
        _                                    => ShellError::IoError(e.to_string()),
    }
}
