use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::io::{self, Read, Write};

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf).map_err(ExecError::Io)?;
        io::stdout().write_all(buf.as_bytes()).map_err(ExecError::Io)?;
        return Ok(0);
    }
    for path in args {
        match fs::read_to_string(path) {
            Ok(content) => io::stdout().write_all(content.as_bytes()).map_err(ExecError::Io)?,
            Err(e) => {
                match e.kind() {
                    std::io::ErrorKind::PermissionDenied => eprintln!("cat: {}: Permission denied", path),
                    std::io::ErrorKind::NotFound         => eprintln!("cat: {}: No such file or directory", path),
                    _                                    => eprintln!("cat: {}: {}", path, e),
                }
                return Ok(1);
            }
        }
    }
    Ok(0)
}
