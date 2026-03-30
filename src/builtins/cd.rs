use crate::error::ExecError;
use crate::util::env::Env;
use std::env;

pub fn run(args: &[String], shell_env: &mut Env) -> Result<i32, ExecError> {
    let target = match args.len() {
        0 => get_home(shell_env)?,
        1 => {
            let arg = &args[0];
            if arg == "~" {
                get_home(shell_env)?
            } else if let Some(rest) = arg.strip_prefix("~/") {
                format!("{}/{}", get_home(shell_env)?, rest)
            } else {
                arg.clone()
            }
        }
        _ => { eprintln!("cd: too many arguments"); return Ok(1); }
    };

    if let Err(e) = env::set_current_dir(&target) {
        match e.kind() {
            std::io::ErrorKind::NotFound         => eprintln!("cd: {}: No such file or directory", target),
            std::io::ErrorKind::PermissionDenied => eprintln!("cd: {}: Permission denied", target),
            std::io::ErrorKind::NotADirectory    => eprintln!("cd: {}: Not a directory", target),
            _                                    => eprintln!("cd: {}: {}", target, e),
        }
        return Ok(1);
    }

    // after a successful set_current_dir, current_dir() may still fail
    // if the directory was deleted between the two calls — fall back to
    // last known valid path, then HOME
    match env::current_dir() {
        Ok(pwd) => {
            let pwd_str = pwd.display().to_string();
            shell_env.set("OLDPWD", shell_env.get("PWD").cloned().unwrap_or_default());
            shell_env.export("PWD", pwd_str);
        }
        Err(_) => {
            let fallback = shell_env.get("OLDPWD")
                .cloned()
                .or_else(|| shell_env.get("HOME").cloned())
                .unwrap_or_else(|| "/".to_string());

            eprintln!("cd: current directory no longer exists, falling back to {}", fallback);

            if let Err(e) = env::set_current_dir(&fallback) {
                eprintln!("cd: fallback failed: {}", e);
                return Ok(1);
            }
            shell_env.export("PWD", fallback);
        }
    }

    Ok(0)
}

fn get_home(shell_env: &Env) -> Result<String, ExecError> {
    shell_env.get("HOME").cloned().ok_or_else(|| {
        eprintln!("cd: HOME not set");
        ExecError::BadRedirection("HOME not set".to_string())
    })
}
