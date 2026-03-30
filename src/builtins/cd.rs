use crate::error::ExecError;
use crate::util::env::Env;
use std::env;

pub fn run(args: &[String], shell_env: &mut Env) -> Result<i32, ExecError> {
    let target = match args.len() {
        0 => shell_env
            .get("HOME")
            .cloned()
            .unwrap_or_else(|| "/".to_string()),
        1 => {
            let arg = &args[0];
            if arg == "~" {
                shell_env.get("HOME").cloned().unwrap_or_else(|| "/".to_string())
            } else if let Some(rest) = arg.strip_prefix("~/") {
                let home = shell_env.get("HOME").cloned().unwrap_or_else(|| "/".to_string());
                format!("{}/{}", home, rest)
            } else if arg == "-" {
                match shell_env.get("OLDPWD").cloned() {
                    Some(p) => p,
                    None => {
                        eprintln!("cd: OLDPWD not set");
                        return Ok(1);
                    }
                }
            } else {
                arg.clone()
            }
        }
        _ => {
            eprintln!("cd: too many arguments");
            return Ok(1);
        }
    };

    if let Err(e) = env::set_current_dir(&target) {
        match e.kind() {
            std::io::ErrorKind::NotFound => eprintln!("cd: {}: No such file or directory", target),
            std::io::ErrorKind::PermissionDenied => eprintln!("cd: {}: Permission denied", target),
            _ => eprintln!("cd: {}: {}", target, e),
        }
        return Ok(1);
    }

    let new_pwd = match std::env::current_dir() {
        Ok(p) => p,
        Err(_) => {
            let home = shell_env.get("HOME").cloned().unwrap_or_else(|| "/".to_string());
            env::set_current_dir(&home).ok();
            std::path::PathBuf::from(home)
        }
    };
    if let Some(old) = shell_env.get("PWD").cloned() {
        shell_env.export("OLDPWD", old);
    }
    shell_env.export("PWD", new_pwd.display().to_string());
    Ok(0)
}
