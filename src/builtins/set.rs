use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> {
    match args {
        [] => {
            let mut pairs: Vec<String> = env
                .get_all()
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect();
            pairs.sort();
            for line in pairs {
                println!("{}", line);
            }
            Ok(0)
        }
        [name, value] => {
            env.set(name, value.clone());
            Ok(0)
        }
        _ => {
            eprintln!("set: usage: set [NAME VALUE]");
            Ok(1)
        }
    }
}
