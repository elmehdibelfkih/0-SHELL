use crate::error::ExecError;
use crate::util::env::Env;

pub mod cat;
pub mod cd;
pub mod cp;
pub mod echo;
pub mod exit;
pub mod ls;
pub mod mkdir;
pub mod mv;
pub mod pwd;
pub mod rm;

pub fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "cat" | "cd" | "cp" | "echo" | "exit" | "ls" | "mkdir" | "mv" | "pwd" | "rm"
    )
}

pub fn run_builtin(name: &str, args: &[String], env: &mut Env) -> Result<i32, ExecError> {
    match name {
        "cat" => cat::run(args, env),
        "cd" => cd::run(args, env),
        "cp" => cp::run(args, env),
        "echo" => echo::run(args, env),
        "exit" => exit::run(args, env),
        "ls" => ls::run(args, env),
        "mkdir" => mkdir::run(args, env),
        "mv" => mv::run(args, env),
        "pwd" => pwd::run(args, env),
        "rm" => rm::run(args, env),
        _ => Err(ExecError::CommandNotFound(name.to_string())),
    }
}
