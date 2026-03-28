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

    for src in sources {
        let src_path = Path::new(src);
        let target = if dest.is_dir() {
            let filename = src_path
                .file_name()
                .ok_or_else(|| ExecError::BadRedirection(src.clone()))?;
            dest.join(filename)
        } else {
            dest.to_path_buf()
        };

        match fs::rename(src, &target) {
            Ok(_) => {}
            Err(e) => {
                if let Some(18) = e.raw_os_error() {
                    fs::copy(src, &target).map_err(|e| match e.kind() {
                        std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(src.clone()),
                        _ => ExecError::Io(e),
                    })?;
                    if src_path.is_dir() {
                        fs::remove_dir_all(src).map_err(ExecError::Io)?;
                    } else {
                        fs::remove_file(src).map_err(ExecError::Io)?;
                    }
                } else {
                    return Err(match e.kind() {
                        std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(src.clone()),
                        _ => ExecError::Io(e),
                    });
                }
            }
        }
    }
    Ok(0)
}