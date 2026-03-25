use crate::util::{command, env::Env, path};

pub struct Completer {}

impl Completer {
    pub fn new() -> Self {
        Completer {}
    }

    /// Generates completion suggestions for the given input line.
    pub fn complete(&self, line: &str, _cursor_pos: usize, env: &Env) -> Vec<String> {
        let trimmed_line = line.trim_start();
        let is_command = !trimmed_line.contains(' ');

        if is_command {
            command::find_command_completions(trimmed_line, env)
        } else {
            // Assuming the last word is a path for completion
            let last_word = line.split_whitespace().last().unwrap_or("");
            path::find_completions(last_word)
        }
    }
}


