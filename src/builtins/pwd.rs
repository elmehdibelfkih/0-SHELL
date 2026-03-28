use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if !args.is_empty() {
        eprintln!("pwd: too many arguments");
        return Ok(1);
    }
    let path = std::env::current_dir().map_err(ExecError::Io)?;
    println!("{}", path.display());
    Ok(0)
}