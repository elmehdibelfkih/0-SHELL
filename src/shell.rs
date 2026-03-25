use crate::error::ShellError;
use crate::job::JobControl;
use crate::lexer::lexer::Lexer;
use crate::lexer::token::Token;
use crate::repl::Repl;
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
}

impl Shell {
    pub fn new() -> Result<Self, ShellError> {
        let mut env = Env::new();
        let config_file: std::path::PathBuf =
            Path::new(env.get("HOME").unwrap_or(&".".to_string())).join(".zeroshrc");
        if config_file.exists() {
            Self::source_rc_file(&mut env, &config_file)?;
        }

        let terminal = if atty::is(Stream::Stdin) {
            Some(Terminal::new()?)
        } else {
            None
        };
        let repl = Repl::new(&env);
        let job_control = JobControl::new();

        Ok(Shell {
            terminal,
            repl,
            job_control,
            env,
        })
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
                        env.set(key, value.to_string());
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
                let line = match self.repl.next_line(&mut self.env)? {
                    Some(line) => line,
                    None => break,
                };

                if line.trim().is_empty() {
                    continue;
                }

                let mut lexer = Lexer::new(&line);
                loop {
                    let token = lexer.next_token();
                    let token_str = format!("{:?}", token);
                    println!("{}", token_str.replace("\n", "\r\n"));
                    if token == Token::Eof {
                        break;
                    }

                    // todo: remove me
                    self.env.set_exit_code(0);
                }
            }
        } else {
            let stdin = io::stdin();
            for line in stdin.lock().lines() {
                let line = line?;
                if line.trim().is_empty() {
                    continue;
                }

                let mut lexer = Lexer::new(line.trim());
                loop {
                    let token = lexer.next_token();
                    let token_str = format!("{:?}", token);
                    println!("{}", token_str.replace("\n", "\r\n"));
                    if token == Token::Eof {
                        break;
                    }
                }
            }
        }
        Ok(())
    }
}
