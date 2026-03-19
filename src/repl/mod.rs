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
    // todo: Repl API
    pub fn new(prompt: Prompt) -> Self {
        Self {
            reader: LineReader::new(&prompt.render()),
            history: History::new(),
            prompt,
        }
    }

    pub fn next_line(&mut self) -> io::Result<Option<String>> {
        self.reader.read_event()
    }
}