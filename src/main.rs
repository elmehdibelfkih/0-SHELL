pub mod job;
pub mod repl;
pub mod sys;
pub mod util;
pub mod error;
mod shell;
use shell::Shell;

fn main() {
    match Shell::new() {
        Ok(mut zero_shell) => {
            if let Err(e) = zero_shell.run() {
                eprintln!("Shell error: {}", e);
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("Failed to start shell: {}", e);
            std::process::exit(1);
        }
    }
}