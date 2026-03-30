use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::path::Path;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.len() < 2 {
        eprintln!("mv: missing operand");
        return Ok(1);
    }
    let dest = Path::new(&args[args.len() - 1]);
    let sources = &args[..args.len() - 1];

    if sources.len() > 1 && !dest.is_dir() {
        eprintln!("mv: target '{}' is not a directory", dest.display());
        return Ok(1);
    }

    if !dest.exists() && sources.len() > 1 {
        eprintln!("mv: target '{}': No such file or directory", dest.display());
        return Ok(1);
    }

    for src in sources {
        if !Path::new(src).exists() {
            eprintln!("mv: cannot stat '{}': No such file or directory", src);
            return Ok(1);
        }
        let src_path = Path::new(src);
        let target = if dest.is_dir() {
            let filename = src_path.file_name()
                .ok_or_else(|| ExecError::BadRedirection(src.clone()))?;
            dest.join(filename)
        } else {
            dest.to_path_buf()
        };

        if let Err(e) = fs::rename(src, &target) {
            // EXDEV: cross-device move, fallback to copy+delete
            if e.raw_os_error() == Some(18) {
                if let Err(e) = fs::copy(src, &target) {
                    match e.kind() {
                        std::io::ErrorKind::PermissionDenied => eprintln!("mv: cannot create '{}': Permission denied", target.display()),
                        _                                    => eprintln!("mv: {}: {}", src, e),
                    }
                    return Ok(1);
                }
                let remove = if src_path.is_dir() { fs::remove_dir_all(src) } else { fs::remove_file(src) };
                if let Err(e) = remove {
                    eprintln!("mv: cannot remove '{}': {}", src, e);
                    return Ok(1);
                }
            } else {
                match e.kind() {
                    std::io::ErrorKind::PermissionDenied => eprintln!("mv: cannot move '{}': Permission denied", src),
                    std::io::ErrorKind::NotFound         => eprintln!("mv: cannot stat '{}': No such file or directory", src),
                    _                                    => eprintln!("mv: {}: {}", src, e),
                }
                return Ok(1);
            }
        }
    }
    Ok(0)
}
