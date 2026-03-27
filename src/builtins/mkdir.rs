use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        return Err(ExecError::BadRedirection("mkdir: missing operand".to_string()));
    }
    for path in args {
        fs::create_dir(path).map_err(|e| ExecError::Io(e))?;
    }
    Ok(0)
}
