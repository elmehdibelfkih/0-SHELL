use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::io::{self, BufRead, Write};

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        let stdin = io::stdin();
        let mut stdin = stdin.lock();
        let mut line = String::new();
        loop {
            line.clear();
            match stdin.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => io::stdout().write_all(line.as_bytes()).map_err(ExecError::Io)?,
                Err(e) => return Err(ExecError::Io(e)),
            }
        }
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
