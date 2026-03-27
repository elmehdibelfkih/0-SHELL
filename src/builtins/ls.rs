use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;

pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> {
    let path = if let Some(path) = args.get(0) {
        path
    } else {
        "."
    };

    let entries = fs::read_dir(path).map_err(|e| ExecError::Io(e))?;

    for entry in entries {
        let entry = entry.map_err(|e| ExecError::Io(e))?;
        let path = entry.path();
        let file_name = path.file_name().unwrap().to_str().unwrap();
        println!("{}", file_name);
    }

    Ok(0)
}
