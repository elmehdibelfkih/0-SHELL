use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.len() != 2 {
        return Err(ExecError::BadRedirection("mv: missing destination file operand after source".to_string()));
    }
    let source = &args[0];
    let dest = &args[1];
    fs::rename(source, dest).map_err(|e| ExecError::Io(e))?;
    Ok(0)
}
