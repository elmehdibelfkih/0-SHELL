use crate::ast::node::{Node, Pipeline};
use crate::builtins::{is_builtin, run_builtin};
use crate::error::ExecError;
use crate::exec::executor::Executor;
use crate::exec::redirection::apply_redirections;
use crate::sys::{self, close, dup2, pipe};
use crate::util::env::Env;
use crate::util::{expand_word, expand_words};

pub fn execute_pipeline(exec: &Executor, node: &Pipeline, env: &mut Env) -> Result<i32, ExecError> {
    let n = node.commands.len();

    let mut pipes: Vec<(i32, i32)> = Vec::with_capacity(n.saturating_sub(1));
    for _ in 0..n.saturating_sub(1) {
        pipes.push(pipe().map_err(ExecError::Io)?);
    }

    let mut pids = Vec::with_capacity(n);

    for (i, cmd) in node.commands.iter().enumerate() {
        match sys::fork().map_err(ExecError::Io)? {
            0 => {
                if i > 0 {
                    dup2(pipes[i - 1].0, 0).map_err(ExecError::Io)?;
                }
                if i < n - 1 {
                    dup2(pipes[i].1, 1).map_err(ExecError::Io)?;
                }
                for &(r, w) in &pipes {
                    close(r).ok();
                    close(w).ok();
                }
                let code = run_pipeline_cmd(exec, cmd, env);
                std::process::exit(code);
            }
            pid => {
                pids.push(pid);
            }
        }
    }

    for (r, w) in pipes {
        close(r).ok();
        close(w).ok();
    }

    if node.background {
        return Ok(0);
    }

    let mut last = 0;
    for pid in pids {
        last = sys::waitpid(pid).map_err(ExecError::Io)?;
    }
    Ok(last)
}

fn run_pipeline_cmd(exec: &Executor, node: &Node, env: &mut Env) -> i32 {
    if let Node::Command(cmd) = node {
        let name = expand_word(&cmd.name, env);
        let args = expand_words(&cmd.args, env);

        if let Err(e) = apply_redirections(&cmd.redirects, env) {
            eprintln!("{}", e);
            return 1;
        }

        if is_builtin(&name) {
            return run_builtin(&name, &args, env).unwrap_or(1);
        }

        // Replaces this child process — no double-fork, no inherited pipe FDs
        Executor::exec_in_child(&name, &args, env);
    }
    // Fallback for nested pipelines, subshells, etc.
    exec.execute(node, env).unwrap_or(1)
}
