mod builtins;
mod error;
mod exec;

use error::ShellError;
use std::io::{self, Write};

use std::env;

fn main() {
    loop {
        let current_path = match env::current_dir() {
            Ok(path) => path,
            Err(_e) => return,
        };
        print!("{}$ ", current_path.display());
        io::stdout().flush().unwrap();

        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }

        let mut parts = input.trim().split_whitespace();
        let cmd = match parts.next() {
            Some(c) => c,
            None => continue,
        };
        let args: Vec<String> = parts.map(String::from).collect();

        if let Err(e) = exec::executor::execute(cmd, args) {
            match e {
                ShellError::ExitCalled(code) => std::process::exit(code),
                _ => eprintln!("{}", e),
            }
        }
    }
}
