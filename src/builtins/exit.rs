use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(_args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    Err(ExecError::ExitShell(0))
}
