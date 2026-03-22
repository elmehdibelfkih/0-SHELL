use atty::Stream;
use crate::job::JobControl;
use crate::repl::Repl;
use crate::sys::Terminal;
use crate::util::env::Env;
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
    pub fn new() -> Self {
        let mut env = Env::new();
        let config_file = Path::new(env.get("HOME").unwrap_or(&".".to_string())).join(".zeroshrc");
        if config_file.exists() {
            Self::source_rc_file(&mut env, &config_file);
        }

        let terminal = if atty::is(Stream::Stdin) {
            match Terminal::new() {
                Ok(term) => Some(term),
                Err(e) => {
                    eprintln!("Failed to initialize terminal: {}", e);
                    None
                }
            }
        } else {
            None
        };
        let repl = Repl::new(&env);
        let job_control = JobControl::new();

        Shell {
            terminal,
            repl,
            job_control,
            env,
        }
    }

    fn source_rc_file(env: &mut Env, path: &Path) {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(_) => return,
        };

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
    }

    pub fn run(&mut self) {
        if let Some(terminal) = &self.terminal {
            terminal.enable_raw_mode().expect("Failed to enable raw mode");

            loop {
                match self.repl.next_line(&self.env) {
                    Ok(Some(line)) => {
                        if line.trim().is_empty() {
                            continue;
                        }

                        println!("Parsing not implemented. Input: {}", line);

                        println!("Execution not implemented.");
                    }
                    Ok(None) => {
                        break;
                    }
                    Err(e) => {
                        eprintln!("Error reading line: {}", e);
                        break;
                    }
                }
            }

            terminal.restore().expect("Failed to restore terminal");
        } else {
            let stdin = io::stdin();
            for line in stdin.lock().lines() {
                let line = line.unwrap_or_default();
                if line.trim().is_empty() {
                    continue;
                }
                
                println!("(Non-interactive) Parsing not implemented. Input: {}", line.trim());
                println!("(Non-interactive) Execution not implemented.");
            }
        }
    }
}