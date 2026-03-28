use crate::error::ShellError;
use std::{env, io};

pub fn run(_args: Vec<String>) -> Result<(), ShellError> {
    if _args.len() > 1 {
        return Err(ShellError::TooManyArguments("".to_string()));
    }
    match env::current_dir() {
        Ok(path) => {
            println!("{}", path.display());
            Ok(())
        }
        Err(e) => Err(error_kind(e)),
    }
}

fn error_kind(e: io::Error) -> ShellError {
    match e.kind() {
        io::ErrorKind::PermissionDenied => ShellError::PermissionDenied("file".to_string()),
        io::ErrorKind::NotFound => ShellError::NotFound("".to_string()),
        _ => ShellError::IoError(e.to_string()),
    }
}
