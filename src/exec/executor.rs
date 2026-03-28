use crate::builtins::{cat, cd, clear, cp, echo, exit, ls, mkdir, mv, pwd, rm};
use crate::error::ShellError;

type BuiltinFn = fn(Vec<String>) -> Result<(), ShellError>;

fn get_builtin_fn(cmd: &str) -> Option<BuiltinFn> {
    match cmd {
        "cd" => Some(cd::run),
        "echo" => Some(echo::run),
        "ls" => Some(ls::run),
        "pwd" => Some(pwd::run),
        "cat" => Some(cat::run),
        "clear" => Some(clear::run),
        "cp" => Some(cp::run),
        "rm" => Some(rm::run),
        "mv" => Some(mv::run),
        "mkdir" => Some(mkdir::run),
        "exit" => Some(exit::run),
        _ => None,
    }
}

pub fn execute(cmd: &str, flags: Vec<String>) -> Result<(), ShellError> {
    match get_builtin_fn(cmd) {
        Some(builtin_fn) => builtin_fn(flags),
        None => Err(ShellError::CommandNotFound(cmd.to_string())),
    }
}
