use crate::ast::node::{Node, Redirection, Subshell};
use crate::builtins::{is_builtin, run_builtin};
use crate::error::ExecError;
use crate::exec::logical::{execute_logical, execute_sequence};
use crate::exec::pipeline::execute_pipeline;
use crate::exec::redirection::{apply_redirections, restore_redirections};
use crate::lexer::token::WordPart;
use crate::sys::{self, fork};
use crate::util::env::Env;
use crate::util::{expand_word, expand_words, resolve_command};

pub struct Executor;

impl Executor {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, node: &Node, env: &mut Env) -> Result<i32, ExecError> {
        match node {
            Node::Assign(a) => {
                let value = expand_word(&a.value, env);
                env.set(&a.name, value);
                Ok(0)
            }
            Node::Command(cmd) => {
                self.execute_command(&cmd.name, &cmd.args, &cmd.redirects, env)
            }
            Node::Logical(l) => execute_logical(self, l, env),
            Node::Sequence(s) => execute_sequence(self, s, env),
            Node::Pipeline(p) => execute_pipeline(self, p, env),
            Node::Subshell(s) => self.execute_subshell(s, env),
        }
    }

    fn execute_command(
        &self,
        name: &[WordPart],
        args: &[Vec<WordPart>],
        redirects: &[Redirection],
        env: &mut Env,
    ) -> Result<i32, ExecError> {
        let name = expand_word(name, env);
        let args = expand_words(args, env);

        let saved_fds = apply_redirections(redirects, env)?;

        let result = if is_builtin(&name) {
            run_builtin(&name, &args, env)
        } else {
            self.execute_external_command(&name, &args, env)
        };

        restore_redirections(saved_fds);
        result
    }

    pub fn exec_in_child(
        name: &str,
        args: &[String],
        env: &Env,
    ) -> ! {
        let resolved = match resolve_command(name, env) {
            Some(p) => p,
            None => {
                eprintln!("{}: command not found", name);
                std::process::exit(127);
            }
        };

        let mut argv: Vec<&str> = Vec::with_capacity(args.len() + 1);
        argv.push(&resolved);
        argv.extend(args.iter().map(String::as_str));

        let env_strs: Vec<String> = env
            .get_exported()
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect();
        let env_ref: Vec<&str> = env_strs.iter().map(String::as_str).collect();

        let _ = sys::execve(&resolved, &argv, &env_ref);
        eprintln!("{}: {}", name, std::io::Error::last_os_error());
        std::process::exit(127);
    }

    fn execute_external_command(
        &self,
        name: &str,
        args: &[String],
        env: &mut Env,
    ) -> Result<i32, ExecError> {
        match fork() {
            Ok(0) => Self::exec_in_child(name, args, env),
            Ok(child_pid) => Ok(sys::waitpid(child_pid)?),
            Err(e) => Err(ExecError::Io(e)),
        }
    }

    fn execute_subshell(&self, node: &Subshell, env: &mut Env) -> Result<i32, ExecError> {
        match fork().map_err(ExecError::Io)? {
            0 => {
                // Child: apply redirections then execute in isolated env
                if let Err(e) = apply_redirections(&node.redirects, env) {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
                let code = self.execute(&node.body, env).unwrap_or(1);
                std::process::exit(code);
            }
            pid => {
                if node.background {
                    return Ok(0);
                }
                sys::waitpid(pid).map_err(ExecError::Io)
            }
        }
    }
}


