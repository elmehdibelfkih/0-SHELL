use std::env;

#[derive(Clone)]
pub struct Prompt {}

impl Prompt {
    pub fn new() -> Self {
        Self {}
    }

    pub fn render(&self) -> String {
        let cwd_path = env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("?"));
        let cwd_string = cwd_path.display().to_string();

        // \x1b[32m sets text to Green. \x1b[34m is Blue. \x1b[0m resets it.
        format!("\x1b[32m{}\x1b[0m$ ", cwd_string)
    }

    /// Calculates the number of printable characters by ignoring ANSI codes
    pub fn visible_len(&self) -> usize {
        let text = self.render();
        let mut len = 0;
        let mut in_escape_sequence = false;

        for c in text.chars() {
            if c == '\x1b' {
                in_escape_sequence = true;
            } else if in_escape_sequence {
                if c.is_ascii_alphabetic() {
                    in_escape_sequence = false;
                }
            } else {
                len += 1;
            }
        }
        len
    }
}