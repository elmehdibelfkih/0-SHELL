use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::path::Path;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.len() < 2 {
        eprintln!("cp: missing operand");
        return Ok(1);
    }
    let dest = Path::new(&args[args.len() - 1]);
    let sources = &args[..args.len() - 1];
    for src in sources {
        if !Path::new(src).exists() {
            eprintln!("cp: cannot stat '{}': No such file or directory", src);
            return Ok(1);
        }
        let target = if dest.is_dir() {
            let filename = Path::new(src).file_name()
                .ok_or_else(|| ExecError::BadRedirection(src.clone()))?;
            dest.join(filename)
        } else {
            dest.to_path_buf()
        };
        if let Err(e) = fs::copy(src, &target) {
            match e.kind() {
                std::io::ErrorKind::PermissionDenied => eprintln!("cp: cannot open '{}' for reading: Permission denied", src),
                std::io::ErrorKind::NotFound         => eprintln!("cp: cannot stat '{}': No such file or directory", src),
                _                                    => eprintln!("cp: {}: {}", src, e),
            }
            return Ok(1);
        }
    }
    Ok(0)
}
