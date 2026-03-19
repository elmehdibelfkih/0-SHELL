use std::io::{self, Read, Write};

pub enum InputEvent {
    Line(String),
    ArrowUp,
    ArrowDown,
    Tab,
    CtrlC,
    CtrlD,
}

pub struct LineReader {
    buffer: String,
    cursor_pos: usize,
    prompt: String,
}

impl LineReader {

    // todo: needed by Repl struct.
    // pub fn current_buffer(&self) -> &str
    // pub fn replace_buffer(&mut self, new: String)
    // pub fn clear(&mut self)

    pub fn new(prompt: &str) -> Self {
        Self {
            buffer: String::new(),
            cursor_pos: 0,
            prompt: prompt.to_string(),
        }
    }

    /// Redraws the current line based on internal state
    fn redraw(&self) -> io::Result<()> {
        let mut stdout = io::stdout();

        // 1. \r moves cursor to start of line
        // 2. \x1b[K clears the entire line from cursor to end
        // 3. Print the prompt and the full buffer
        write!(stdout, "\r\x1b[K{}{}", self.prompt, self.buffer)?;

        // 4. Move the cursor back to the correct logical position.
        // If cursor_pos is at the end of the string, it stays there.
        // Otherwise, we calculate the absolute column position.
        let absolute_cursor = self.prompt.len() + self.cursor_pos;
        if absolute_cursor > 0 {
            // \x1b[<N>C moves cursor to the right by N columns
            write!(stdout, "\r\x1b[{}C", absolute_cursor)?;
        } else {
            write!(stdout, "\r")?;
        }

        stdout.flush()
    }

    pub fn read_event(&mut self) -> io::Result<Option<String>> {
        self.buffer.clear();
        self.cursor_pos = 0;

        // Initial draw of the prompt
        self.redraw()?;

        loop {
            let mut byte = [0; 1];
            if io::stdin().read(&mut byte)? == 0 {
                continue;
            }

            match byte[0] {
                4 => {
                    // Ctrl+D
                    if self.buffer.is_empty() {
                        return Ok(None);
                    }
                }
                13 => {
                    // Enter
                    io::stdout().write_all(b"\r\n")?;
                    io::stdout().flush()?;
                    return Ok(Some(self.buffer.clone()));
                }
                127 | 8 => {
                    // Backspace
                    if self.cursor_pos > 0 {
                        // Remove the character exactly before the cursor
                        self.buffer.remove(self.cursor_pos - 1);
                        self.cursor_pos -= 1;
                        self.redraw()?;
                    }
                }
                27 => {
                    // Escape Sequence
                    let mut seq = [0; 2];
                    if io::stdin().read(&mut seq)? == 2 {
                        if seq[0] == b'[' {
                            match seq[1] {
                                b'C' => {
                                    // Right Arrow
                                    if self.cursor_pos < self.buffer.len() {
                                        self.cursor_pos += 1;
                                        self.redraw()?;
                                    }
                                }
                                b'D' => {
                                    // Left Arrow
                                    if self.cursor_pos > 0 {
                                        self.cursor_pos -= 1;
                                        self.redraw()?;
                                    }
                                }
                                b'A' => { // Up Arrow (History Placeholder)
                                    // We will implement history retrieval here
                                }
                                b'B' => { // Down Arrow (History Placeholder)
                                    // We will implement history retrieval here
                                }
                                _ => {}
                            }
                        }
                    }
                }
                9 => { // Tab (Completion Placeholder)
                    // We will implement auto-completion logic here
                }
                32..=126 => {
                    // Printable Characters
                    let c = byte[0] as char;
                    // Insert at the specific cursor position (handles mid-line typing)
                    self.buffer.insert(self.cursor_pos, c);
                    self.cursor_pos += 1;
                    self.redraw()?;
                }
                _ => {}
            }
        }
    }
}
