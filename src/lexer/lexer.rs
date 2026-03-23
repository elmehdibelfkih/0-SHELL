use crate::lexer::token::Token;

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
            b'"' | b'\'' => {
                let s = self.read_string(self.ch);
                Token::String(s)
            }
            0 => Token::Eof,
            _ => {
                if Self::is_identifier_start(self.ch) {
                    let literal = self.read_identifier();
                    if let Ok(num) = literal.parse::<u32>() {
                        // This is a simplification. In a real shell, whether
                        // a number is a `Token::Number` is context-dependent
                        // (e.g., for redirections). For now, we'll assume
                        // any standalone number is a `Number` token.
                        return Token::Number(num);
                    }
                    return Token::Word(literal);
                } else {
                    self.read_char();
                    Token::Illegal
                }
            }
        };

        token
    }

    fn read_string(&mut self, quote: u8) -> String {
        self.read_char(); // Consume the opening quote
        let start = self.position;
        while self.ch != quote && self.ch != 0 {
            self.read_char();
        }
        let result = String::from_utf8_lossy(&self.input[start..self.position]).to_string();
        self.read_char(); // Consume the closing quote
        result
    }

    fn read_identifier(&mut self) -> String {
        let start = self.position;
        while Self::is_identifier_char(self.ch) {
            self.read_char();
        }
        String::from_utf8_lossy(&self.input[start..self.position]).to_string()
    }

    fn is_identifier_start(ch: u8) -> bool {
        ch.is_ascii_alphanumeric() || ch == b'-' || ch == b'.' || ch == b'/' || ch == b'_'
    }

    fn is_identifier_char(ch: u8) -> bool {
        ch.is_ascii_alphanumeric() || ch == b'-' || ch == b'.' || ch == b'/' || ch == b'_'
    }

    fn skip_whitespace(&mut self) {
        while self.ch.is_ascii_whitespace() && self.ch != b'\n' {
            self.read_char();
        }
    }
}
