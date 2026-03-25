use crate::error;
use crate::repl::completion::{Completer, find_common_prefix};
use crate::repl::history::History;
use crate::repl::prompt::Prompt;
use crate::util::env::Env;
use std::io::{self, Read, Write};
// use crate::error::exit_status::SUCCESS as code;

pub struct LineReader {
    buffer: String,
    cursor_pos: usize,
    history_search_prefix: Option<String>,
    // Used to track if the last action was a completion, for the "show list on second tab" feature.
    last_completion_part: Option<String>,
    last_rendered_lines: usize,
}

impl LineReader {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            cursor_pos: 0,
            history_search_prefix: None,
            last_completion_part: None,
            last_rendered_lines: 0,
        }
    }

    /// Handles completion logic.
    /// Returns `Some(suggestions)` if a list should be displayed.
    /// Returns `None` if a completion was applied directly.
    fn handle_completion(&mut self, completer: &Completer, env: &mut Env) -> Option<Vec<String>> {
        let part_to_complete = self
            .buffer
            .split_whitespace()
            .last()
            .unwrap_or("")
            .to_string();
        let suggestions = completer.complete(&self.buffer, self.cursor_pos, env);

        if suggestions.is_empty() {
            self.last_completion_part = None;
            return None;
        }

        if suggestions.len() == 1 {
            self.apply_completion(&part_to_complete, &suggestions[0]);
            self.last_completion_part = None;
            None
        } else {
            let common_prefix = find_common_prefix(&suggestions);
            if !common_prefix.is_empty() && common_prefix.len() > part_to_complete.len() {
                self.apply_completion(&part_to_complete, &common_prefix);
                self.last_completion_part = Some(common_prefix);
                None
            } else if Some(&part_to_complete) == self.last_completion_part.as_ref() {
                // User pressed tab again without changing input, show suggestions.
                self.last_completion_part = None;
                Some(suggestions)
            } else {
                self.last_completion_part = Some(part_to_complete);
                None
            }
        }
    }

    fn apply_completion(&mut self, part: &str, replacement: &str) {
        let part_start = self.buffer.rfind(part).unwrap_or(self.buffer.len());
        self.buffer.replace_range(part_start.., replacement);
        self.cursor_pos = self.buffer.len();
    }

    fn redraw(&mut self, prompt_text: &str, prompt_visible_len: usize) -> io::Result<()> {
        let mut stdout = io::stdout();
        if self.last_rendered_lines > 1 {
            write!(stdout, "\x1b[{}A", self.last_rendered_lines - 1)?;
        }
        write!(stdout, "\r\x1b[J")?;
        write!(
            stdout,
            "{}{}",
            prompt_text,
            self.buffer.replace("\n", "\r\n")
        )?;

        self.last_rendered_lines = self.buffer.lines().count().max(1);

        let mut cursor_row = 0;
        let mut cursor_col = prompt_visible_len;

        for (i, c) in self.buffer.chars().enumerate() {
            if i >= self.cursor_pos {
                break;
            }

            if c == '\n' {
                cursor_row += 1;
                cursor_col = 0;
            } else if c == '\r' {
                cursor_col = 0;
            } else {
                cursor_col += 1;
            }
        }

        let total_rows = self.last_rendered_lines.saturating_sub(1);
        if total_rows > cursor_row {
            write!(stdout, "\x1b[{}A", total_rows - cursor_row)?;
        }
        write!(stdout, "\r")?;
        if cursor_col > 0 {
            write!(stdout, "\x1b[{}C", cursor_col)?;
        }

        stdout.flush()
    }

    pub fn read_event(
        &mut self,
        history: &mut History,
        prompt: &Prompt,
        completer: &Completer,
        env: &mut Env,
    ) -> io::Result<Option<String>> {
        history.reset_index();
        self.buffer.clear();
        self.cursor_pos = 0;
        self.history_search_prefix = None;
        self.last_completion_part = None;
        self.last_rendered_lines = 0;

        let prompt_text = prompt.render(env);
        let prompt_visible_len = prompt.visible_len(env);

        self.redraw(&prompt_text, prompt_visible_len)?;

        loop {
            let mut byte = [0; 1];
            if io::stdin().read(&mut byte)? == 0 {
                continue;
            }

            // Any key press other than Tab should reset the "double tap" logic
            if byte[0] != 9 {
                self.last_completion_part = None;
            }

            match byte[0] {
                3 => {
                    // Ctrl-C
                    io::stdout().write_all(b"\r\n")?;
                    io::stdout().flush()?;
                    env.set_exit_code(error::exit_status::TERMINATED_BY_CTRL_C);
                    return Ok(Some(String::new()));
                }
                4 => {
                    // Ctrl-D
                    if self.buffer.is_empty() {
                        return Ok(None);
                    }
                }
                9 => {
                    // Tab
                    if let Some(suggestions) = self.handle_completion(completer, env) {
                        // The completer wants us to show a list.
                        let mut stdout = io::stdout();
                        write!(stdout, "\r\n")?;
                        let mut count = 0;
                        for suggestion in &suggestions {
                            write!(stdout, "{:<20}", suggestion)?;
                            count += 1;
                            if count % 4 == 0 {
                                write!(stdout, "\r\n")?;
                            }
                        }
                        write!(stdout, "\r\n")?;
                    }
                    // Always redraw after handling completion
                    self.redraw(&prompt_text, prompt_visible_len)?;
                }
                12 => {
                    // Ctrl-L
                    // Clear screen, move cursor to top, and redraw the prompt and buffer.
                    io::stdout().write_all(b"\x1b[2J\x1b[H")?;
                    io::stdout().flush()?;
                    self.redraw(&prompt_text, prompt_visible_len)?;
                }
                13 => {
                    // Enter
                    io::stdout().write_all(b"\r\n")?;
                    io::stdout().flush()?;
                    return Ok(Some(self.buffer.clone()));
                }
                                127 | 8 => { // Backspace
                                    self.history_search_prefix = None;
                                    if self.cursor_pos > 0 {
                                        self.buffer.remove(self.cursor_pos - 1);
                                        self.cursor_pos -= 1;
                                        self.redraw(&prompt_text, prompt_visible_len)?;
                                    }
                                }
                27 => {
                    // Escape sequence
                    let mut seq = [0; 2];
                    if io::stdin().read(&mut seq)? != 2 || seq[0] != b'[' {
                        continue;
                    }
                    match seq[1] {
                        b'A' => {
                            // Up arrow
                            // println!("{} {}", self.buffer.len(), 1);
                            if self.history_search_prefix.is_none() {
                                self.history_search_prefix = Some(self.buffer.clone());
                            }
                            if let Some(prev) = history
                                .get_previous(self.history_search_prefix.as_deref().unwrap_or(""))
                            {
                                self.buffer = prev;
                                self.cursor_pos = self.buffer.len();
                                self.redraw(&prompt_text, prompt_visible_len)?;
                            }
                        }
                        b'B' => {
                            // Down arrow
                            if self.history_search_prefix.is_none() {
                                self.history_search_prefix = Some(self.buffer.clone());
                            }
                            if let Some(next) = history
                                .get_next(self.history_search_prefix.as_deref().unwrap_or(""))
                            {
                                self.buffer = next;
                            } else {
                                self.buffer = self.history_search_prefix.take().unwrap_or_default();
                            }
                            self.cursor_pos = self.buffer.len();
                            self.redraw(&prompt_text, prompt_visible_len)?;
                        }
                        b'C' => {
                            // Right arrow
                            if self.cursor_pos < self.buffer.len() {
                                self.cursor_pos += 1;
                                self.redraw(&prompt_text, prompt_visible_len)?;
                            }
                        }
                        b'D' => {
                            // Left arrow
                            if self.cursor_pos > 0 {
                                self.cursor_pos -= 1;
                                self.redraw(&prompt_text, prompt_visible_len)?;
                            }
                        }
                        _ => {}
                    }
                }
                                32..=126 => { // Printable ASCII
                                    self.history_search_prefix = None;
                                    let c = byte[0] as char;
                                    self.buffer.insert(self.cursor_pos, c);
                                    self.cursor_pos += 1;
                                    self.redraw(&prompt_text, prompt_visible_len)?;
                                }
                _ => {}
            }
        }
    }
}
