use crate::error::ShellError;

pub fn run(_args: Vec<String>) -> Result<(), ShellError> {
    println!("exit");
    Ok(())
}
