pub mod history;
pub mod prompt;
pub mod reader;
pub mod completion;

use crate::util::env::Env;
use self::history::History;
use self::prompt::Prompt;
use self::reader::LineReader;
use self::completion::Completer;
use crate::util::input;
use std::io;

pub struct Repl {
    reader: LineReader,
    history: History,
    prompt: Prompt,
    completer: Completer,
}

impl Repl {
    pub fn new(env: &Env) -> Self {
        Self {
            reader: LineReader::new(),
            history: History::new(env),
            prompt: Prompt::new(),
            completer: Completer::new(),
        }
    }

    pub fn next_line(&mut self, env: &mut Env) -> io::Result<Option<String>> {
        let mut full_line = String::new();

        self.prompt.set_continuation(false);
        let first_line = self
            .reader
            .read_event(&mut self.history, &self.prompt, &self.completer, env)?;
        match first_line {
            Some(line) => {
                full_line.push_str(&line);
            }
            None => return Ok(None),
        }

        while !input::is_line_complete(&full_line) {
            full_line.push('\n');
            self.prompt.set_continuation(true);
            match self.reader.read_event(&mut self.history, &self.prompt, &self.completer, env)? {
                Some(next_part) => {
                    full_line.push_str(&next_part);
                }
                None => {
                    // User pressed Ctrl+D on an empty continuation line.
                    // Ignore it and just show the continuation prompt again.
                    continue;
                }
            }
        }

        self.prompt.set_continuation(false);

        if !full_line.trim().is_empty() {
            self.history.add(full_line.clone());
            println!("{}", full_line);
        }

        Ok(Some(full_line))
    }
}
 