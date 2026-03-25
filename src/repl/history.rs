use crate::util::env::Env;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;

const DEFAULT_HISTSIZE: usize = 1000;

pub struct History {
    entries: Vec<String>,
    path: Option<PathBuf>,
    max_size: usize,
    current_index: usize,
    last_prefix: Option<String>,
}

impl History {
    pub fn new(env: &Env) -> Self {
        let histfile_path = env.get("HISTFILE").map(PathBuf::from);
        let max_size = env
            .get("HISTSIZE")
            .and_then(|s| s.parse().ok())
            .unwrap_or(DEFAULT_HISTSIZE);

        let mut history = Self {
            entries: Vec::new(),
            path: histfile_path,
            max_size,
            current_index: 0,
            last_prefix: None,
        };

        if let Some(path) = &history.path {
            if let Ok(file) = File::open(path) {
                let reader = BufReader::new(file);
                history.entries = reader
                    .lines()
                    .filter_map(Result::ok)
                    .map(|line| {
                        if line.starts_with(':') {
                            if let Some(pos) = line.find(';') {
                                return line[pos + 1..].to_string();
                            }
                        }
                        line
                    })
                    .collect();
                history.current_index = history.entries.len();
            }
        }
        history
    }

    pub fn add(&mut self, command: String) {
        if command.trim().is_empty() {
            return;
        }

        self.entries.push(command.clone());
        self.current_index = self.entries.len();

        if let Some(path) = &self.path {
            if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
                if let Err(e) = writeln!(file, "{}", command) {
                    eprintln!("Failed to write to history file: {}", e);
                }
            }
        }

        if self.entries.len() > self.max_size {
            let overflow = self.entries.len() - self.max_size;
            self.entries.drain(0..overflow);
            self.current_index = self.entries.len();
            if let Some(path) = &self.path {
                if let Ok(mut file) = OpenOptions::new()
                    .create(true)
                    .write(true)
                    .truncate(true)
                    .open(path)
                {
                    for entry in &self.entries {
                        if let Err(e) = writeln!(file, "{}", entry) {
                            eprintln!("Failed to write to history file: {}", e);
                        }
                    }
                }
            }
        }
    }

    pub fn get_previous(&mut self, prefix: &str) -> Option<String> {
        if self.last_prefix.as_deref() != Some(prefix) {
            self.current_index = self.entries.len();
        }
        self.last_prefix = Some(prefix.to_string());

        let mut i = self.current_index;
        while i > 0 {
            i -= 1;
            if self.entries[i].starts_with(prefix) {
                self.current_index = i;
                return Some(self.entries[i].clone());
            }
        }
        None
    }

    pub fn get_next(&mut self, prefix: &str) -> Option<String> {
        if self.last_prefix.as_deref() != Some(prefix) {
            self.current_index = self.entries.len();
        }
        self.last_prefix = Some(prefix.to_string());

        if self.current_index >= self.entries.len() {
            return None;
        }

        let mut i = self.current_index + 1;
        while i < self.entries.len() {
            if self.entries[i].starts_with(prefix) {
                self.current_index = i;
                return Some(self.entries[i].clone());
            }
            i += 1;
        }

        self.current_index = self.entries.len();
        None
    }

    pub fn reset_index(&mut self) {
        self.current_index = self.entries.len();
        self.last_prefix = None;
    }
}
