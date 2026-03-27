use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(_args: &[String], env: &mut Env) -> Result<i32, ExecError> {
    println!("{}", env.get("PWD").cloned().unwrap_or_default());
    Ok(0)
}

