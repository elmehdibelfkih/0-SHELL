use crate::error::ShellError;
use std::io::{self, Write};

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    writeln!(io::stdout(), "{}", args.join(" ")).map_err(|e| ShellError::IoError(e.to_string()))
}
