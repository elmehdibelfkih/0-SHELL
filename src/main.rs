pub mod job;
pub mod repl;
pub mod sys;
pub mod util;
mod shell;
use shell::Shell;

fn main() {
    let mut zero_shell = Shell::new();
    zero_shell.run();
    // zero_shell.

}