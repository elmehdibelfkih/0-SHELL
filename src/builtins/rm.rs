use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        eprintln!("rm: missing operand");
        return Ok(1);
    }
    let flag_r = args[0] == "-r";
    let targets = if flag_r { &args[1..] } else { &args[..] };

    if targets.is_empty() {
        eprintln!("rm: missing operand");
        return Ok(1);
    }

    for target in targets {
        let meta = fs::metadata(target).map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(target.clone()),
            _ => ExecError::Io(e),
        })?;
        if meta.is_dir() {
            if !flag_r {
                eprintln!("rm: cannot remove '{}': Is a directory", target);
                return Ok(1);
            }
            fs::remove_dir_all(target).map_err(ExecError::Io)?;
        } else {
            fs::remove_file(target).map_err(ExecError::Io)?;
        }
    }
    Ok(0)
}