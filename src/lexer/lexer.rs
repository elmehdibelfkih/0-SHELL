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
                    let start = self.position;
                    while self.ch.is_ascii_alphanumeric() || self.ch == b'_' {
                        self.read_char();
                    }
                    let var_name =
                        String::from_utf8_lossy(&self.input[start..self.position]).to_string();
                    parts.push(WordPart::Variable(var_name));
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
        self.is_word_char(ch) && ch != b'\'' && ch != b'"' && ch != b'$'
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_ascii_whitespace() && self.ch != b'\n' {
            self.read_char();
        }
    }
}
