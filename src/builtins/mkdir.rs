use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        return Ok(1);
    }
    for dir in args {
        if let Err(e) = fs::create_dir(dir) {
            match e.kind() {
                std::io::ErrorKind::PermissionDenied => eprintln!("mkdir: cannot create directory '{}': Permission denied", dir),
                std::io::ErrorKind::AlreadyExists    => eprintln!("mkdir: cannot create directory '{}': File exists", dir),
                std::io::ErrorKind::NotFound         => eprintln!("mkdir: cannot create directory '{}': No such file or directory", dir),
                _                                    => eprintln!("mkdir: {}: {}", dir, e),
            }
            return Ok(1);
        }
    }
    Ok(0)
}
