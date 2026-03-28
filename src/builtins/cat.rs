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
        let content = fs::read_to_string(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(path.clone()),
            _ => ExecError::Io(e),
        })?;
        io::stdout().write_all(content.as_bytes()).map_err(ExecError::Io)?;
    }
    Ok(0)
}