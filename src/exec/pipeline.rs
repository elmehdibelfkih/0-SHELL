use crate::ast::node::{Node, Pipeline};
use crate::builtins::{is_builtin, run_builtin};
use crate::error::ExecError;
use crate::exec::executor::Executor;
use crate::exec::redirection::apply_redirections;
use crate::job::JobControl;
use crate::sys::{self, close, dup2, pipe};
use crate::util::env::Env;
use crate::util::{expand_word, expand_words};
use libc::{SIGINT, SIGQUIT, SIGTSTP, SIGTTIN, SIGTTOU};

pub fn execute_pipeline(
    exec: &Executor,
    node: &Pipeline,
    env: &mut Env,
    jc: &mut JobControl,
) -> Result<i32, ExecError> {
    let n = node.commands.len();

    let mut pipes: Vec<(i32, i32)> = Vec::with_capacity(n.saturating_sub(1));
    for _ in 0..n.saturating_sub(1) {
        pipes.push(pipe().map_err(ExecError::Io)?);
    }

    let mut pids = Vec::with_capacity(n);
    let mut pgid: libc::pid_t = 0; // first child's pid becomes the pgid

    for (i, cmd) in node.commands.iter().enumerate() {
        match sys::fork().map_err(ExecError::Io)? {
            0 => {
                // Child: join the pipeline's process group
                let pid = sys::getpid();
                let my_pgid = if pgid == 0 { pid } else { pgid };
                sys::setpgid(pid, my_pgid).ok();

                // Restore default signal handlers
                for sig in [SIGINT, SIGQUIT, SIGTSTP, SIGTTIN, SIGTTOU] {
                    sys::restore_default_signal(sig).ok();
                }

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
                let code = run_pipeline_cmd(exec, cmd, env, jc);
                std::process::exit(code);
            }
            pid => {
                if pgid == 0 {
                    pgid = pid;
                }
                // Parent also sets pgid (race-free)
                sys::setpgid(pid, pgid).ok();
                pids.push(pid);
            }
        }
    }

    for (r, w) in pipes {
        close(r).ok();
        close(w).ok();
    }

    let command = pipeline_command_string(node, env);

    if node.background {
        let jid = jc.manager.add(pgid, pids, command);
        println!("[{}] {}", jid, pgid);
        return Ok(0);
    }

    // Foreground: give terminal to pipeline's pgid
    sys::tcsetpgrp(libc::STDIN_FILENO, pgid).ok();
    let jid = jc.manager.add(pgid, pids, command);
    let code = crate::builtins::job_control::wait_for_job(jid, &mut jc.manager)?;
    sys::tcsetpgrp(libc::STDIN_FILENO, jc.shell_pgid).ok();

    exec.reap_background_jobs(jc);
    Ok(code)
}

fn run_pipeline_cmd(exec: &Executor, node: &Node, env: &mut Env, jc: &mut JobControl) -> i32 {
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

        Executor::exec_in_child(&name, &args, env);
    }
    exec.execute(node, env, jc).unwrap_or(1)
}

fn pipeline_command_string(node: &Pipeline, env: &Env) -> String {
    node.commands
        .iter()
        .map(|cmd| {
            if let Node::Command(c) = cmd {
                let name = expand_word(&c.name, env);
                let args = crate::util::expand_words(&c.args, env);
                if args.is_empty() {
                    name
                } else {
                    format!("{} {}", name, args.join(" "))
                }
            } else {
                String::new()
            }
        })
        .collect::<Vec<_>>()
        .join(" | ")
}
