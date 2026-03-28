use crate::error::ShellError;
use std::fs;

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::MissingArgument);
    }
    for dir in &args {
        fs::create_dir(dir).map_err(|e| error_kind(e, dir.clone()))?;
    }
    Ok(())
}

fn error_kind(e: std::io::Error, path: String) -> ShellError {
    match e.kind() {
        std::io::ErrorKind::NotFound => ShellError::NotFound(path),
        std::io::ErrorKind::PermissionDenied => ShellError::PermissionDenied(path),
        std::io::ErrorKind::AlreadyExists => ShellError::AlreadyExists(path),
        _ => ShellError::IoError(e.to_string()),
    }
}
