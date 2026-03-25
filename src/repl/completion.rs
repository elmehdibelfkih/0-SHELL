
use crate::util::{command, path, env::Env};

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

/// Finds the longest common prefix from a vector of strings.
pub fn find_common_prefix(strings: &[String]) -> String {
    if strings.is_empty() {
        return String::new();
    }

    let mut prefix = String::new();
    let first = &strings[0];

    for (i, char) in first.char_indices() {
        for s in strings.iter().skip(1) {
            if s.len() <= i || s.chars().nth(i) != Some(char) {
                return prefix;
            }
        }
        prefix.push(char);
    }

    prefix
}
