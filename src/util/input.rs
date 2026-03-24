//! Utilities for handling and validating user input.

pub fn is_line_complete(line: &str) -> bool {
    let mut in_single_quotes = false;
    let mut in_double_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                // Skip the next character (escaped)
                chars.next();
            }
            '\'' => {
                if !in_double_quotes {
                    in_single_quotes = !in_single_quotes;
                }
            }
            '"' => {
                if !in_single_quotes {
                    in_double_quotes = !in_double_quotes;
                }
            }
            _ => (),
        }
    }

    !in_single_quotes && !in_double_quotes
}
