use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::path::Path;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.len() < 2 {
        eprintln!("cp: missing operand");
        return Ok(1);
    }
    let dest = Path::new(&args[args.len() - 1]);
    let sources = &args[..args.len() - 1];
    for src in sources {
        let target = if dest.is_dir() {
            let filename = Path::new(src).file_name()
                .ok_or_else(|| ExecError::BadRedirection(src.clone()))?;
            dest.join(filename)
        } else {
            dest.to_path_buf()
        };
        fs::copy(src, &target).map_err(|e| match e.kind() {
            std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(src.clone()),
            _ => ExecError::Io(e),
        })?;
    }
    Ok(0)
}