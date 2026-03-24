use crate::util::env::Env;
use git2::{Repository, StatusOptions};
use std::path::Path;

#[derive(Clone, Default)]
pub struct Prompt {
    continuation: bool,
}

impl Prompt {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_continuation(&mut self, continuation: bool) {
        self.continuation = continuation;
    }

    pub fn is_continuation(&self) -> bool {
        self.continuation
    }

    fn get_git_info(&self, env: &Env) -> Option<(String, bool)> {
        let current_dir: &Path = env.get("PWD").map(Path::new)?;
        let repo: Repository = Repository::discover(current_dir).ok()?;
        let head: git2::Reference<'_> = repo.head().ok()?;
        let branch: String = head.shorthand().map(|s| s.to_string())?;

        // Configure performance-optimized status options
        let mut opts: StatusOptions = StatusOptions::new();
        opts.include_untracked(true)
            .recurse_untracked_dirs(false) // Critical for performance
            .include_ignored(false);

        let is_dirty = match repo.statuses(Some(&mut opts)) {
            Ok(statuses) => !statuses.is_empty(),
            Err(_) => false,
        };

        Some((branch, is_dirty))
    }

    pub fn render(&self, env: &Env) -> String {
        if self.continuation {
            return "> ".to_string();
        }

        let cwd_path: &Path = env
            .get("PWD")
            .map(Path::new)
            .unwrap_or_else(|| Path::new("?"));
        let current_dir = cwd_path.file_name().and_then(|n| n.to_str()).unwrap_or("?");

        let git_info: Option<(String, bool)> = self.get_git_info(env);

        let git_part = if let Some((branch, is_dirty)) = git_info {
            let dirty_indicator = if is_dirty {
                " \x1b[33m✗\x1b[0m"
            } else {
                ""
            };

            format!(
                " \x1b[1;34mgit:(\x1b[0m\x1b[1;31m{}\x1b[0m\x1b[1;34m){}\x1b[0m",
                branch, dirty_indicator
            )
        } else {
            "".to_string()
        };

        let exit_code = env.get_exit_code();
        let prompt_symbol = if exit_code == 0 {
            // "\x1b[32m➜ \x1b[0m"
            "\x1b[35m➜ \x1b[0m"
        } else {
            "\x1b[31m➜ \x1b[0m"
        };

        format!(
            "{} \x1b[1;36m{}{}\x1b[0m ",
            prompt_symbol, current_dir, git_part
        )
    }

    pub fn visible_len(&self, env: &Env) -> usize {
        if self.continuation {
            return 2;
        }
        let text = self.render(env);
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