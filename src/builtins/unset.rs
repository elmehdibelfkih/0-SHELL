use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        eprintln!("unset: usage: unset NAME [NAME ...]");
        return Ok(1);
    }
    for name in args {
        env.remove(name);
    }
    Ok(0)
}
