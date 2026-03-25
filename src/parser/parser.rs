use crate::ast::node::Node;
use crate::error::parse_error::ParseError;
use crate::lexer::lexer::Lexer;
use crate::lexer::token::Token;
use crate::parser::grammar;
use crate::parser::precedence;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    /// Runs the lexer on `input`, collects all tokens, and sets the cursor to 0.
    pub fn new(input: &str) -> Self {
        let mut lexer = Lexer::new(input);
        let mut tokens = Vec::new();
        loop {
            let token = lexer.next_token();
            let is_eof = token == Token::Eof;
            tokens.push(token);
            if is_eof {
                break;
            }
        }
        Self { tokens, pos: 0 }
    }

    pub fn peek(&self) -> &Token {
        &self.tokens[self.pos]
    }

    pub fn advance(&mut self) -> Token {
        let token = self.tokens[self.pos].clone();
        if self.pos + 1 < self.tokens.len() {
            self.pos += 1;
        }
        token
    }

    pub fn expect(&mut self, expected: &Token) -> Result<(), ParseError> {
        let current = self.peek();
        if std::mem::discriminant(current) == std::mem::discriminant(expected) {
            self.advance();
            Ok(())
        } else {
            Err(ParseError::UnexpectedToken(format!("{:?}", current)))
        }
    }

    pub fn parse(&mut self) -> Result<Node, ParseError> {
        let node = self.parse_expression(0)?;
        match self.peek() {
            Token::Eof | Token::Newline => Ok(node),
            other => Err(ParseError::UnexpectedToken(format!("{:?}", other))),
        }
    }

    /// The Pratt loop. Parses an expression whose operators have binding power
    /// greater than `min_bp`.
    ///
    /// Steps:
    ///   1. Consume the current token and call `nud` to get the left node.
    ///   2. Peek at the next token and look up its infix binding power.
    ///   3. If left_bp <= min_bp, stop and return left.
    ///   4. Consume the operator and call `led` to extend the left node.
    ///   5. Repeat from step 2.
    pub(crate) fn parse_expression(&mut self, min_bp: u8) -> Result<Node, ParseError> {
        let token = self.advance();
        let mut left = grammar::nud(self, token)?;

        loop {
            let op = self.peek();
            let (left_bp, right_bp) = match precedence::infix_binding_power(op) {
                Some(bp) => bp,
                None => break,
            };
            if left_bp <= min_bp {
                break;
            }
            let op = self.advance();
            left = grammar::led(self, left, op, right_bp)?;
        }

        Ok(left)
    }
}
