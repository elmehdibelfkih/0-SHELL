use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    let code = match args.len() {
        0 => 0,
        1 => {
            let code = args[0]
                .parse::<i128>()
                .map_err(|_| ExecError::ExitShell(1))?;
            (code % 256) as i32
        }
        _ => {
            eprintln!("exit: too many arguments");
            return Ok(1);
        }
    };
    Err(ExecError::ExitShell(code))
}
