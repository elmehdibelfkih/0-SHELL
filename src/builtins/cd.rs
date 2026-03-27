use std::env;
use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> {
    let target = if let Some(path) = args.get(0) {
        path.clone()
    } else {
        env.get("HOME").cloned().unwrap_or("/".to_string())
    };

    let new_dir = if target == "-" {
        env.get("OLDPWD").cloned().unwrap_or(".".to_string())
    } else {
        target
    };

    let root = std::path::Path::new(&new_dir);
    if let Err(e) = env::set_current_dir(&root) {
        return Err(ExecError::BadRedirection(format!(
            "cd: {}: {}",
            new_dir, e
        )));
    }

    let old_pwd = env.get("PWD").cloned().unwrap_or_default();
    env.export("OLDPWD", old_pwd);
    let new_pwd = env::current_dir().unwrap().to_string_lossy().to_string();
    env.export("PWD", new_pwd);

    Ok(0)
}
