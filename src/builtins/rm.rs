use crate::error::ShellError;
use std::fs;

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.is_empty() {
        return Err(ShellError::MissingArgument);
    }

    let flag_r = args[0] == "-r";
    let targets = if flag_r { &args[1..] } else { &args[..] };

    if targets.is_empty() {
        return Err(ShellError::MissingArgument);
    }

    for target in targets {
        let meta = fs::metadata(target).map_err(|e| error_kind(e, target.clone()))?;
        if meta.is_dir() {
            if !flag_r {
                return Err(ShellError::IsADirectory(target.clone()));
            }
            fs::remove_dir_all(target).map_err(|e| error_kind(e, target.clone()))?;
        } else {
            fs::remove_file(target).map_err(|e| error_kind(e, target.clone()))?;
        }
    }
    Ok(())
}

fn error_kind(e: std::io::Error, path: String) -> ShellError {
    match e.kind() {
        std::io::ErrorKind::NotFound         => ShellError::NotFound(path),
        std::io::ErrorKind::PermissionDenied => ShellError::PermissionDenied(path),
        _                                    => ShellError::IoError(e.to_string()),
    }
}
