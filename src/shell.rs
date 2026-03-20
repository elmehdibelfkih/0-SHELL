use atty::Stream;
use crate::job::JobControl;
use crate::repl::Repl;
use crate::sys::Terminal;
use crate::util::env::Env;
use std::io::{self, BufRead};

pub struct Shell {
    terminal: Option<Terminal>,
    repl: Repl,
    job_control: JobControl,
    env: Env,
    exit_status: i32,
}

impl Shell {
    pub fn new() -> Self {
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
        let repl = Repl::new();
        let job_control = JobControl::new();
        let env = Env::new();

        Shell {
            terminal,
            repl,
            job_control,
            env,
            exit_status: 0,
        }
    }

    pub fn run(&mut self) {
        if let Some(terminal) = &self.terminal {
            // Interactive mode
            terminal.enable_raw_mode().expect("Failed to enable raw mode");

            loop {
                match self.repl.next_line() {
                    Ok(Some(line)) => {
                        if line.trim().is_empty() {
                            continue;
                        }

                        // 1. Parse the input into an AST
                        // let ast = Parser::new(&line).parse();
                        println!("Parsing not implemented. Input: {}", line);

                        // 2. Execute the command
                        // self.execute(ast);
                        println!("Execution not implemented.");
                    }
                    Ok(None) => {
                        // Ctrl-D or end of input
                        break;
                    }
                    Err(e) => {
                        eprintln!("Error reading line: {}", e);
                        break; // or continue, depending on desired behavior
                    }
                }
            }

            terminal.restore().expect("Failed to restore terminal");
        } else {
            // Non-interactive mode (e.g., from a pipe)
            let stdin = io::stdin();
            for line in stdin.lock().lines() {
                let line = line.unwrap_or_default();
                if line.trim().is_empty() {
                    continue;
                }
                
                // 1. Parse the input into an AST
                // let ast = Parser::new(&line).parse();
                println!("(Non-interactive) Parsing not implemented. Input: {}", line.trim());

                // 2. Execute the command
                // self.execute(ast);
                println!("(Non-interactive) Execution not implemented.");
            }
        }
    }
}