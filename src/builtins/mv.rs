use crate::error::ShellError;
use std::fs;
use std::path::Path;

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    if args.len() < 2 {
        return Err(ShellError::MissingArgument);
    }

    let dest = Path::new(&args[args.len() - 1]);
    let sources = &args[..args.len() - 1];

    if sources.len() > 1 && !dest.is_dir() {
        return Err(ShellError::NotADirectory(dest.display().to_string()));
    }

    for src in sources {
        let src_path = Path::new(src);

        let target = if dest.is_dir() {
            let filename = src_path
                .file_name()
                .ok_or_else(|| ShellError::InvalidArgument(src.clone()))?;
            dest.join(filename)
        } else {
            dest.to_path_buf()
        };

        match fs::rename(src, &target) {
            Ok(_) => {}
            Err(e) => {
                // 🔥 cross-device fallback
                if let Some(18) = e.raw_os_error() {
                    fs::copy(src, &target)
                        .map_err(|e| error_kind(e, src.clone()))?;

                    if src_path.is_dir() {
                        fs::remove_dir_all(src)
                            .map_err(|e| error_kind(e, src.clone()))?;
                    } else {
                        fs::remove_file(src)
                            .map_err(|e| error_kind(e, src.clone()))?;
                    }
                } else {
                    return Err(error_kind(e, src.clone()));
                }
            }
        }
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
