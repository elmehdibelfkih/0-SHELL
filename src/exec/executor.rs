use crate::ast::node::{Node, Redirection, Subshell};
use crate::builtins::{is_builtin, is_job_builtin, run_builtin, run_job_builtin};
use crate::error::ExecError;
use crate::exec::logical::{execute_logical, execute_sequence};
use crate::exec::pipeline::execute_pipeline;
use crate::exec::redirection::{apply_redirections, restore_redirections};
use crate::job::{JobControl, JobState};
use crate::lexer::token::WordPart;
use crate::sys::{self, fork};
use crate::util::env::Env;
use crate::util::{expand_word, expand_words, resolve_command};
use libc::{SIGINT, SIGQUIT, SIGTSTP, SIGTTIN, SIGTTOU};

pub struct Executor;

impl Executor {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        node: &Node,
        env: &mut Env,
        jc: &mut JobControl,
    ) -> Result<i32, ExecError> {
        match node {
            Node::Assign(a) => {
                let value = expand_word(&a.value, env);
                env.set(&a.name, value);
                Ok(0)
            }
            Node::Command(cmd) => {
                self.execute_command(&cmd.name, &cmd.args, &cmd.redirects, env, jc)
            }
            Node::Logical(l) => execute_logical(self, l, env, jc),
            Node::Sequence(s) => execute_sequence(self, s, env, jc),
            Node::Pipeline(p) => execute_pipeline(self, p, env, jc),
            Node::Subshell(s) => self.execute_subshell(s, env, jc),
        }
    }

    fn execute_command(
        &self,
        name: &[WordPart],
        args: &[Vec<WordPart>],
        redirects: &[Redirection],
        env: &mut Env,
        jc: &mut JobControl,
    ) -> Result<i32, ExecError> {
        let name = expand_word(name, env);
        let args = expand_words(args, env);

        if is_job_builtin(&name) {
            return run_job_builtin(&name, &args, jc);
        }

        let saved_fds = apply_redirections(redirects, env)?;

        let result = if is_builtin(&name) {
            run_builtin(&name, &args, env)
        } else {
            self.execute_external_command(&name, &args, env, jc, false)
        };

        restore_redirections(saved_fds);
        result
    }

    pub fn exec_in_child(name: &str, args: &[String], env: &Env) -> ! {
        // Restore default signal handlers in child
        for sig in [SIGINT, SIGQUIT, SIGTSTP, SIGTTIN, SIGTTOU] {
            sys::restore_default_signal(sig).ok();
        }

        let resolved = match resolve_command(name, env) {
            Some(p) => p,
            None => {
                eprintln!("command {} not found", name);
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

    pub fn execute_external_command(
        &self,
        name: &str,
        args: &[String],
        env: &mut Env,
        jc: &mut JobControl,
        background: bool,
    ) -> Result<i32, ExecError> {
        let command_str = format!(
            "{}{}",
            name,
            if args.is_empty() {
                String::new()
            } else {
                format!(" {}", args.join(" "))
            }
        );

        match fork() {
            Ok(0) => {
                // Child: put itself in its own process group
                let pid = sys::getpid();
                sys::setpgid(pid, pid).ok();
                if !background {
                    sys::tcsetpgrp(libc::STDIN_FILENO, pid).ok();
                }
                Self::exec_in_child(name, args, env)
            }
            Ok(child_pid) => {
                // Parent: also set pgid (race-free double-set)
                sys::setpgid(child_pid, child_pid).ok();

                if background {
                    let jid = jc.manager.add(child_pid, vec![child_pid], command_str);
                    println!("[{}] {}", jid, child_pid);
                    return Ok(0);
                }

                // Foreground: give terminal to child
                sys::tcsetpgrp(libc::STDIN_FILENO, child_pid).ok();

                let jid = jc.manager.add(child_pid, vec![child_pid], command_str);
                let code = crate::builtins::job_control::wait_for_job(jid, &mut jc.manager)?;

                // Restore terminal to shell
                sys::tcsetpgrp(libc::STDIN_FILENO, jc.shell_pgid).ok();

                // Print notification for any jobs that finished while we waited
                self.reap_background_jobs(jc);

                Ok(code)
            }
            Err(e) => Err(ExecError::Io(e)),
        }
    }

    fn execute_subshell(
        &self,
        node: &Subshell,
        env: &mut Env,
        jc: &mut JobControl,
    ) -> Result<i32, ExecError> {
        match fork().map_err(ExecError::Io)? {
            0 => {
                let pid = sys::getpid();
                sys::setpgid(pid, pid).ok();
                if let Err(e) = apply_redirections(&node.redirects, env) {
                    eprintln!("{}", e);
                    std::process::exit(1);
                }
                let code = self.execute(&node.body, env, jc).unwrap_or(1);
                std::process::exit(code);
            }
            pid => {
                sys::setpgid(pid, pid).ok();
                if node.background {
                    let cmd = format!("( ... )");
                    let jid = jc.manager.add(pid, vec![pid], cmd);
                    println!("[{}] {}", jid, pid);
                    return Ok(0);
                }
                sys::tcsetpgrp(libc::STDIN_FILENO, pid).ok();
                let jid = jc.manager.add(pid, vec![pid], "( ... )".into());
                let code = crate::builtins::job_control::wait_for_job(jid, &mut jc.manager)?;
                sys::tcsetpgrp(libc::STDIN_FILENO, jc.shell_pgid).ok();
                Ok(code)
            }
        }
    }

    /// Non-blocking reap of finished background jobs; prints notifications.
    pub fn reap_background_jobs(&self, jc: &mut JobControl) {
        while let Ok(Some((pid, status))) = sys::waitpid_nohang() {
            if let Some(job) = jc.manager.get_by_pid_mut(pid) {
                let jid = job.jid;
                let cmd = job.command.clone();
                match status {
                    crate::sys::WaitStatus::Exited(c) | crate::sys::WaitStatus::Signaled(c) => {
                        job.state = JobState::Done(c);
                        let label = if matches!(status, crate::sys::WaitStatus::Signaled(_)) {
                            "Terminated"
                        } else {
                            "Done"
                        };
                        println!("[{}]+ {}\t\t\t{}", jid, label, cmd);
                    }
                    crate::sys::WaitStatus::Stopped(_) => {
                        job.state = JobState::Stopped;
                        println!("[{}]+ Stopped\t\t\t{}", jid, cmd);
                    }
                    _ => {}
                }
            }
        }
        jc.manager.remove_done();
    }
}
