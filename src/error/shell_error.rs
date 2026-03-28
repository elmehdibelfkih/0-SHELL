#[allow(dead_code)]
pub enum ShellError {
    // parser
    SyntaxError(String),

    // command
    CommandNotFound(String),
    InvalidArgument(String),
    TooManyArguments(String),
    MissingArgument,

    // filesystem
    PermissionDenied(String),
    NotFound(String),
    AlreadyExists(String),
    NotADirectory(String),
    IsADirectory(String),

    // io
    IoError(String),

    // env
    EnvVarNotFound(String),

    // process
    ExitCalled(i32),
}

impl std::fmt::Display for ShellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShellError::SyntaxError(msg) => write!(f, "syntax error: {}", msg),
            ShellError::CommandNotFound(cmd) => write!(f, "command {} not found", cmd),
            ShellError::InvalidArgument(arg) => write!(f, "invalid argument: {}", arg),
            ShellError::TooManyArguments(cmd) => write!(f, "too many arguments {}", cmd),
            ShellError::MissingArgument => write!(f, "missing argument"),
            ShellError::PermissionDenied(path) => write!(f, "{}: permission denied", path),
            ShellError::NotFound(path) => write!(f, "{}: no such file or directory", path),
            ShellError::AlreadyExists(path) => write!(f, "{}: already exists", path),
            ShellError::NotADirectory(path) => write!(f, "{}: not a directory", path),
            ShellError::IsADirectory(path) => write!(f, "{}: is a directory", path),
            ShellError::IoError(msg) => write!(f, "io error: {}", msg),
            ShellError::EnvVarNotFound(var) => write!(f, "{}: environment variable not found", var),
            ShellError::ExitCalled(code) => write!(f, "exit: {}", code),
        }
    }
}

impl std::fmt::Debug for ShellError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}
