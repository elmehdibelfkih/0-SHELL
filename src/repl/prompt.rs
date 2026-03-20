use std::env;
use git2::Repository;

#[derive(Clone)]
pub struct Prompt {}

impl Prompt {
    pub fn new() -> Self {
        Self {}
    }

    fn get_git_branch(&self) -> Option<String> {
        let current_dir = env::current_dir().ok()?;
        let repo = Repository::discover(current_dir).ok()?;
        let head = repo.head().ok()?;
        head.shorthand().map(|s| s.to_string())
    }

    pub fn render(&self) -> String {
        let cwd_path = env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("?"));
        let current_dir = cwd_path.file_name().unwrap_or_default().to_str().unwrap_or("?");

        let git_branch = self.get_git_branch();

        let git_part = if let Some(branch) = git_branch {
            format!(" \x1b[1;34mgit:(\x1b[0m\x1b[1;31m{}\x1b[0m\x1b[1;34m)\x1b[0m", branch)
        } else {
            "".to_string()
        };

        format!("\x1b[34m➜ \x1b[0m \x1b[1;36m{}{}\x1b[0m$ ", current_dir, git_part)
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