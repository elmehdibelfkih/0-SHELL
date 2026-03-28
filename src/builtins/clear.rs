use crate::error::ShellError;

pub fn run(_args: Vec<String>) -> Result<(), ShellError> {
    print!("\x1B[3J\x1B[2J\x1B[1;1H");
    Ok(())
}
