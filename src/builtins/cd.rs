use crate::error::ShellError;
use std::{env, io};

pub fn run(_args: Vec<String>) -> Result<(), ShellError> {
    let target = match _args.len() {
        0 => env::var("HOME").map_err(|_| ShellError::EnvVarNotFound("HOME".to_string()))?,
        1 => {
            let arg = &_args[0];
            if arg == "~" {
                env::var("HOME").map_err(|_| ShellError::EnvVarNotFound("HOME".to_string()))?
            } else if let Some(rest) = arg.strip_prefix("~/") {
                format!(
                    "{}/{}",
                    env::var("HOME").map_err(|_| ShellError::EnvVarNotFound("HOME".to_string()))?,
                    rest
                )
            } else {
                arg.clone()
            }
        }
        _ => {
            return Err(ShellError::TooManyArguments(
                "to many arguments for cd".to_string(),
            ));
        }
    };
    match env::set_current_dir(&target) {
        Ok(_) => Ok(()),
        Err(e) => Err(error_kind(e, target)),
    }
}

fn error_kind(e: io::Error, path: String) -> ShellError {
    match e.kind() {
        io::ErrorKind::NotFound => ShellError::NotFound(path),
        io::ErrorKind::PermissionDenied => ShellError::PermissionDenied(path),
        io::ErrorKind::InvalidInput => ShellError::NotADirectory(path),
        _ => ShellError::IoError(e.to_string()),
    }
}
