use crate::error::ExecError;
use crate::error::ShellError;
use crate::exec::executor::Executor;
use crate::job::JobControl;
use crate::parser::parser::Parser;
use crate::repl::Repl;
use crate::signal::handler::SignalManager;
use crate::sys::Terminal;
use crate::util::env::Env;
use atty::Stream;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;

pub struct Shell {
    terminal: Option<Terminal>,
    repl: Repl,
    job_control: JobControl,
    env: Env,
    executor: Executor,
}

impl Shell {
    pub fn new() -> Result<Self, ShellError> {
        let mut env = Env::new();
        let config_file: std::path::PathBuf =
            Path::new(env.get("HOME").unwrap_or(&".".to_string())).join(".zeroshrc");
        if config_file.exists() {
            Self::source_rc_file(&mut env, &config_file)?;
        }

        // Shell ignores job-control signals; children restore defaults
        SignalManager::setup_shell_signals()?;

        let terminal = if atty::is(Stream::Stdin) {
            Some(Terminal::new()?)
        } else {
            None
        };
        let repl = Repl::new(&env);
        let job_control = JobControl::new();

        Ok(Shell { terminal, repl, job_control, env, executor: Executor::new() })
    }

    fn source_rc_file(env: &mut Env, path: &Path) -> Result<(), ShellError> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        for line in reader.lines() {
            if let Ok(line) = line {
                let line = line.trim();
                if line.starts_with("export ") {
                    let parts: Vec<&str> = line[7..].splitn(2, '=').collect();
                    if parts.len() == 2 {
                        let key = parts[0];
                        let value = parts[1].trim_matches('"');
                        env.export(key, value.to_string());
                    }
                }
            }
        }
        Ok(())
    }

    pub fn run(&mut self) -> Result<(), ShellError> {
        if let Some(terminal) = &self.terminal {
            terminal.enable_raw_mode()?;

            loop {
                // Reap any finished background jobs before showing prompt
                self.executor.reap_background_jobs(&mut self.job_control);

                let line = match self.repl.next_line(&mut self.env)? {
                    Some(line) => line,
                    None => break,
                };

                if line.trim().is_empty() {
                    continue;
                }

                match Parser::new(&line).parse() {
                    Ok(node) => {
                        terminal.restore().ok();
                        // println!("{:?}",node);
                        let result =
                            self.executor.execute(&node, &mut self.env, &mut self.job_control);

                        terminal.enable_raw_mode().ok();
                        match result {
                            Ok(code) => self.env.set_exit_code(code),
                            Err(ExecError::ExitShell(code)) => {
                                self.env.set_exit_code(code);
                                break;
                            }
                            Err(e) => {
                                eprint!("\r{}", e);
                                self.env.set_exit_code(1);
                            }
                        }
                    }
                    Err(e) => {
                        eprint!("\rparse error: {}\r\n", e);
                        self.env.set_exit_code(1);
                    }
                }
            }
        } else {
            let stdin = io::stdin();
            for line in stdin.lock().lines() {
                let line = line?;
                if line.trim().is_empty() {
                    continue;
                }

                match Parser::new(line.trim()).parse() {
                    Ok(node) => {
                        match self.executor.execute(&node, &mut self.env, &mut self.job_control) {
                            Ok(code) => self.env.set_exit_code(code),
                            Err(ExecError::ExitShell(code)) => {
                                self.env.set_exit_code(code);
                                break;
                            }
                            Err(e) => {
                                eprintln!("{}", e);
                                self.env.set_exit_code(1);
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("parse error: {}", e);
                        self.env.set_exit_code(1);
                    }
                }
            }
        }
        Ok(())
    }
}
