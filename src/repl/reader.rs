use crate::repl::history::History;
use crate::repl::prompt::Prompt;
use crate::util::env::Env;
use std::io::{self, Read, Write};

pub struct LineReader {
    buffer: String,
    cursor_pos: usize,
    history_search_prefix: Option<String>,
}

impl LineReader {
    pub fn new() -> Self {
        Self {
            buffer: String::new(),
            cursor_pos: 0,
            history_search_prefix: None,
        }
    }

    fn redraw(&self, prompt_text: &str, prompt_visible_len: usize) -> io::Result<()> {
        let mut stdout = io::stdout();

        write!(stdout, "\r\x1b[K{}{}", prompt_text, self.buffer)?;

        let absolute_cursor = prompt_visible_len + self.cursor_pos;
        if absolute_cursor > 0 {
            write!(stdout, "\r\x1b[{}C", absolute_cursor)?;
        } else {
            write!(stdout, "\r")?;
        }

        stdout.flush()
    }

    pub fn read_event(
        &mut self,
        history: &mut History,
        prompt: &Prompt,
        env: &Env,
    ) -> io::Result<Option<String>> {
        self.buffer.clear();
        self.cursor_pos = 0;
        self.history_search_prefix = None;

        let prompt_text = prompt.render(env);
        let prompt_visible_len = prompt.visible_len(env);

        self.redraw(&prompt_text, prompt_visible_len)?;

        loop {
            let mut byte = [0; 1];
            if io::stdin().read(&mut byte)? == 0 {
                continue;
            }

            match byte[0] {
                4 => {
                    // Ctrl-D
                    if self.buffer.is_empty() {
                        return Ok(None);
                    }
                }
                13 => {
                    // Enter
                    io::stdout().write_all(b"\r\n")?;
                    io::stdout().flush()?;
                    let result = self.buffer.clone();
                    if !result.is_empty() {
                        history.add(result.clone());
                    }
                    return Ok(Some(result));
                }
                127 | 8 => {
                    // Backspace
                    if self.cursor_pos > 0 {
                        self.buffer.remove(self.cursor_pos - 1);
                        self.cursor_pos -= 1;
                        self.redraw(&prompt_text, prompt_visible_len)?;
                    }
                    self.history_search_prefix = None;
                }
                27 => {
                    // Escape sequence
                    let mut seq = [0; 2];
                    if io::stdin().read(&mut seq)? == 2 && seq[0] == b'[' {
                        match seq[1] {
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
                            b'A' => {
                                // Up arrow
                                if self.history_search_prefix.is_none() {
                                    self.history_search_prefix = Some(self.buffer.clone());
                                }
                                if let Some(prev) =
                                    history.get_previous(self.history_search_prefix.as_deref().unwrap_or(""))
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
                                if let Some(next) =
                                    history.get_next(self.history_search_prefix.as_deref().unwrap_or(""))
                                {
                                    self.buffer = next;
                                } else {
                                    self.buffer = self.history_search_prefix.take().unwrap_or_default();
                                }
                                self.cursor_pos = self.buffer.len();
                                self.redraw(&prompt_text, prompt_visible_len)?;
                            }
                            _ => {}
                        }
                    }
                }
                32..=126 => {
                    // Printable ASCII
                    let c = byte[0] as char;
                    self.buffer.insert(self.cursor_pos, c);
                    self.cursor_pos += 1;
                    self.redraw(&prompt_text, prompt_visible_len)?;
                    self.history_search_prefix = None;
                }
                _ => {}
            }
        }
    }
}
