use crate::builtins::{cat, cd, cp, echo, exit, ls, mkdir, mv, pwd, rm};
use crate::error::ShellError;

type BuiltinFn = fn(Vec<String>) -> Result<(), ShellError>;

fn get_builtin_fn(cmd: &str) -> Option<BuiltinFn> {
    match cmd {
        "cd" => Some(cd::run),
        "echo" => Some(echo::run),
        "ls" => Some(ls::run),
        "pwd" => Some(pwd::run),
        "cat" => Some(cat::run),
        "cp" => Some(cp::run),
        "rm" => Some(rm::run),
        "mv" => Some(mv::run),
        "mkdir" => Some(mkdir::run),
        "exit" => Some(exit::run),
        _ => None,
    }
}

fn execute(cmd: &str, flags: Vec<String>) -> Result<(), ShellError> {
    if let Some(builtin_fn) = get_builtin_fn(cmd) {
        builtin_fn(flags)?;
    }   
    Err(ShellError::Syntaxerror)
}
