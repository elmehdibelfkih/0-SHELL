use crate::error::ShellError;

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    let code = match args.len() {
        0 => 0,
        1 => {
            let code = args[0]
                .parse::<i128>()
                .map_err(|_| ShellError::ExitCalled(1))?;
            (code % 256) as i32
        }
        _ => return Err(ShellError::TooManyArguments("".to_string())),
    };
    Err(ShellError::ExitCalled(code))
}
