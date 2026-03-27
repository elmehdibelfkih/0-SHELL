use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    let output = args.join(" ");
    println!("{}", output);
    Ok(0)
}
