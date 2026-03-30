use crate::lexer::token::{Token, WordPart};

pub struct Lexer<'a> {
    input: &'a [u8],
    position: usize,
    read_position: usize,
    ch: u8,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        let mut lexer = Lexer {
            input: input.as_bytes(),
            position: 0,
            read_position: 0,
            ch: 0,
        };
        lexer.read_char();
        lexer
    }

    fn read_char(&mut self) {
        if self.read_position >= self.input.len() {
            self.ch = 0;
        } else {
            self.ch = self.input[self.read_position];
        }
        self.position = self.read_position;
        self.read_position += 1;
    }

    fn peek_char(&self) -> u8 {
        if self.read_position >= self.input.len() {
            0
        } else {
            self.input[self.read_position]
        }
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let token = match self.ch {
            b'(' => {
                self.read_char();
                Token::LParen
            }
            b')' => {
                self.read_char();
                Token::RParen
            }
            b';' => {
                self.read_char();
                Token::Sequence
            }
            b'|' => {
                if self.peek_char() == b'|' {
                    self.read_char();
                    self.read_char();
                    Token::Or
                } else {
                    self.read_char();
                    Token::Pipe
                }
            }
            b'&' => {
                if self.peek_char() == b'&' {
                    self.read_char();
                    self.read_char();
                    Token::And
                } else {
                    self.read_char();
                    Token::Background
                }
            }
            b'<' => {
                if self.peek_char() == b'<' {
                    self.read_char();
                    self.read_char();
                    Token::RedirectHereDoc
                } else {
                    self.read_char();
                    Token::RedirectIn
                }
            }
            b'>' => {
                if self.peek_char() == b'>' {
                    self.read_char();
                    self.read_char();
                    Token::RedirectAppend
                } else {
                    self.read_char();
                    Token::RedirectOut
                }
            }
            b'\n' => {
                self.read_char();
                Token::Newline
            }
            0 => Token::Eof,
            _ => {
                if self.is_word_char(self.ch) {
                    return self.read_word();
                } else {
                    self.read_char();
                    Token::Illegal
                }
            }
        };

        token
    }

    fn read_word(&mut self) -> Token {
        let mut parts = Vec::new();

        while self.is_word_char(self.ch) {
            match self.ch {
                b'\'' => {
                    self.read_char();
                    let start = self.position;
                    while self.ch != b'\'' && self.ch != 0 {
                        self.read_char();
                    }
                    let literal =
                        String::from_utf8_lossy(&self.input[start..self.position]).to_string();
                    parts.push(WordPart::SingleQuoted(literal));

                    if self.ch == b'\'' {
                        self.read_char();
                    }
                }
                b'"' => {
                    self.read_char();
                    let start = self.position;
                    while self.ch != b'"' && self.ch != 0 {
                        self.read_char();
                    }
                    let literal =
                        String::from_utf8_lossy(&self.input[start..self.position]).to_string();
                    parts.push(WordPart::DoubleQuoted(literal));

                    if self.ch == b'"' {
                        self.read_char();
                    }
                }
                b'$' => {
                    self.read_char();
                    // Special single-char variables: $? $$ $0
                    if matches!(self.ch, b'?' | b'$' | b'0') && {
                        let next = self.peek_char();
                        next == 0
                            || next.is_ascii_whitespace()
                            || self.is_operator_char(next)
                            || next == b'"'
                            || next == b'\''
                            || next == b'\n'
                    } {
                        let name = (self.ch as char).to_string();
                        self.read_char();
                        parts.push(WordPart::Variable(name));
                    } else {
                        let start = self.position;
                        while self.ch.is_ascii_alphanumeric() || self.ch == b'_' {
                            self.read_char();
                        }
                        let var_name =
                            String::from_utf8_lossy(&self.input[start..self.position]).to_string();
                        parts.push(WordPart::Variable(var_name));
                    }
                }
                b'\\' => {
                    self.read_char();
                    if self.ch == b'\n' {
                        self.read_char();
                    } else if self.ch != 0 {
                        let escaped = (self.ch as char).to_string();
                        self.read_char();
                        parts.push(WordPart::Literal(escaped));
                    }
                }
                _ => {
                    let start = self.position;
                    while self.is_literal_char(self.ch) {
                        self.read_char();
                    }
                    let literal =
                        String::from_utf8_lossy(&self.input[start..self.position]).to_string();
                    parts.push(WordPart::Literal(literal));
                }
            }
        }

        if parts.len() >= 1 {
            if let WordPart::Literal(s) = &parts[0] {
                if let Some(eq) = s.find('=') {
                    let name = &s[..eq];
                    if !name.is_empty()
                        && name.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                    {
                        let after_eq = s[eq + 1..].to_string();
                        let name = name.to_string();
                        let mut value: Vec<WordPart> = Vec::new();
                        if !after_eq.is_empty() {
                            value.push(WordPart::Literal(after_eq));
                        }
                        // remaining parts after the first literal (quotes, variables)
                        value.extend_from_slice(&parts[1..]);
                        return Token::Assign { name, value };
                    }
                }
            }
        }

        if parts.len() == 1 {
            if let WordPart::Literal(s) = &parts[0] {
                if let Ok(num) = s.parse::<u32>() {
                    // Check if it's not followed by more word characters, e.g. "123foo"
                    if !self.is_word_char(self.ch) {
                        return Token::Number(num);
                    }
                }
            }
        }

        if parts.is_empty() {
            Token::Illegal
        } else {
            Token::Word(parts)
        }
    }

    fn is_word_char(&self, ch: u8) -> bool {
        !ch.is_ascii_whitespace() && ch != 0 && !self.is_operator_char(ch) && ch != b'\n'
    }

    fn is_operator_char(&self, ch: u8) -> bool {
        matches!(ch, b'|' | b'&' | b';' | b'(' | b')' | b'<' | b'>')
    }

    fn is_literal_char(&self, ch: u8) -> bool {
        self.is_word_char(ch) && ch != b'\'' && ch != b'"' && ch != b'$' && ch != b'\\'
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_ascii_whitespace() && self.ch != b'\n' {
            self.read_char();
        }
    }
}
