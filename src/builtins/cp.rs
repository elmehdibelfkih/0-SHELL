use crate::error::ShellError;
use std::fs;
use std::path::Path;

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.len() < 2 {
        return Err(ShellError::MissingArgument);
    }

    let dest = Path::new(&args[args.len() - 1]);
    let sources = &args[..args.len() - 1];

    for src in sources {
        let target = if dest.is_dir() {
            let filename = Path::new(src).file_name()
                .ok_or_else(|| ShellError::InvalidArgument(src.clone()))?;
            dest.join(filename)
        } else {
            dest.to_path_buf()
        };
        fs::copy(src, &target).map_err(|e| error_kind(e, src.clone()))?;
    }
    Ok(())
}

fn error_kind(e: std::io::Error, path: String) -> ShellError {
    match e.kind() {
        std::io::ErrorKind::NotFound         => ShellError::NotFound(path),
        std::io::ErrorKind::PermissionDenied => ShellError::PermissionDenied(path),
        std::io::ErrorKind::AlreadyExists    => ShellError::AlreadyExists(path),
        _                                    => ShellError::IoError(e.to_string()),
    }
}
