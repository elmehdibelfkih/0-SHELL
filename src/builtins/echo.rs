use crate::error::ExecError;
use crate::util::env::Env;
use std::io::{self, Write};

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    writeln!(io::stdout(), "{}", args.join(" ")).map_err(ExecError::Io)?;
    Ok(0)
}
