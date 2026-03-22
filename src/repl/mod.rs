// In 0-SHELL/src/repl/mod.rs
pub mod history;
pub mod prompt;
pub mod reader;

use crate::util::env::Env;
use self::history::History;
use self::prompt::Prompt;
use self::reader::LineReader;
use std::io;

pub struct Repl {
    reader: LineReader,
    history: History,
    prompt: Prompt,
}

impl Repl {
    pub fn new() -> Self {
        Self {
            reader: LineReader::new(),
            history: History::new(),
            prompt: Prompt::new(),
        }
    }

    pub fn next_line(&mut self, env: &Env) -> io::Result<Option<String>> {
        // Utilize split borrowing to pass both history and prompt
        self.reader
            .read_event(&mut self.history, &self.prompt, env)
    }
}