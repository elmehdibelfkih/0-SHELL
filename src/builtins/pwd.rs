use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if !args.is_empty() {
        eprintln!("pwd: too many arguments");
        return Ok(1);
    }
    match std::env::current_dir() {
        Ok(path) => { println!("{}", path.display()); Ok(0) }
        Err(e) => {
            match e.kind() {
                std::io::ErrorKind::PermissionDenied => eprintln!("pwd: Permission denied"),
                std::io::ErrorKind::NotFound         => eprintln!("pwd: current directory has been deleted"),
                _                                    => eprintln!("pwd: {}", e),
            }
            Ok(1)
        }
    }
}
