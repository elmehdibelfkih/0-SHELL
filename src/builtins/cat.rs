use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    for file in args {
        let content = fs::read_to_string(file).map_err(|e| ExecError::Io(e))?;
        print!("{}", content);
    }
    Ok(0)
}
