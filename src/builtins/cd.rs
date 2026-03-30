use crate::error::ExecError;
use crate::util::env::Env;
use std::env;

pub fn run(args: &[String], shell_env: &mut Env) -> Result<i32, ExecError> {
    let target = match args.len() {
        0 => shell_env
            .get("HOME")
            .cloned()
            .ok_or_else(|| ExecError::BadRedirection("HOME not set".to_string()))?,
        1 => {
            let arg = &args[0];
            if arg == "~" {
                shell_env
                    .get("HOME")
                    .cloned()
                    .ok_or_else(|| ExecError::BadRedirection("HOME not set".to_string()))?
            } else if let Some(rest) = arg.strip_prefix("~/") {
                let home = shell_env
                    .get("HOME")
                    .cloned()
                    .ok_or_else(|| ExecError::BadRedirection("HOME not set".to_string()))?;
                format!("{}/{}", home, rest)
            } else {
                arg.clone()
            }
        }
        _ => {
            eprintln!("cd: too many arguments");
            return Ok(1);
        }
    };
    env::set_current_dir(&target).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => ExecError::BadRedirection(format!("{}: No such file or directory", target)),
        std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(target),
        _ => ExecError::Io(e),
    })?;
    shell_env.export("PWD", std::env::current_dir().unwrap().display().to_string());
    Ok(0)
}