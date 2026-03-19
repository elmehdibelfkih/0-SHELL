// In 0-SHELL/src/repl/mod.rs
pub mod history;
pub mod prompt;
pub mod reader;

use std::io;
use self::history::History;
use self::prompt::Prompt;
use self::reader::LineReader;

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

    pub fn next_line(&mut self) -> io::Result<Option<String>> {
        // Utilize split borrowing to pass both history and prompt
        self.reader.read_event(&mut self.history, &self.prompt)
    }
}