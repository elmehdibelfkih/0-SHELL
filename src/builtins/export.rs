use crate::error::ExecError;
use crate::util::env::Env;

pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        let mut pairs: Vec<String> = env
            .get_exported()
            .iter()
            .map(|(k, v)| format!("export {}={}", k, v))
            .collect();
        pairs.sort();
        for line in pairs {
            println!("{}", line);
        }
        return Ok(0);
    }

    for arg in args {
        match arg.find('=') {
            Some(eq) => {
                let name = &arg[..eq];
                let value = arg[eq + 1..].to_string();
                if is_valid_name(name) {
                    env.export(name, value);
                } else {
                    eprintln!("export: `{}': not a valid identifier", name);
                    return Ok(1);
                }
            }
            None => {
                if is_valid_name(arg) {
                    env.export_name(arg);
                } else {
                    eprintln!("export: `{}': not a valid identifier", arg);
                    return Ok(1);
                }
            }
        }
    }

    Ok(0)
}

fn is_valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
