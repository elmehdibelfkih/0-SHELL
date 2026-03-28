use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        eprintln!("mkdir: missing operand");
        return Ok(1);
    }
    for dir in args {
        fs::create_dir(dir).map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(dir.clone()),
            _ => ExecError::Io(e),
        })?;
    }
    Ok(0)
}