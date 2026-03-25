use crate::ast::command::Command;
use crate::ast::node::{Logical, Node, Pipeline, Sequence};
use crate::ast::operator::LogicalOp;
use crate::ast::redirection::{RedirType, Redirection};
use crate::error::parse_error::ParseError;
use crate::lexer::token::{Token, WordPart};
use crate::parser::parser::Parser;

/// Null denotation — what a token means at the START of an expression.
///
/// Implemented per step:
///   Step 4+8 — Word   → Node::Command
///   Step 9   — LParen → Node::Subshell
pub fn nud(parser: &mut Parser, token: Token) -> Result<Node, ParseError> {
    match token {
        // Steps 4 + 8: Word → Node::Command
        Token::Word(parts) => {
            let name = parts;
            let mut args: Vec<Vec<WordPart>> = Vec::new();
            let mut redirects: Vec<Redirection> = Vec::new();

            loop {
                match parser.peek() {
                    Token::Word(_) => {
                        if let Token::Word(parts) = parser.advance() {
                            args.push(parts);
                        }
                    }
                    Token::Number(n) => {
                        let n = *n;
                        // A number is only valid here as an fd prefix (e.g. 2>).
                        // If the next token is a redirect op, parse as redirection.
                        // Otherwise treat as a plain arg.
                        parser.advance();
                        match parser.peek() {
                            Token::RedirectIn
                            | Token::RedirectOut
                            | Token::RedirectAppend
                            | Token::RedirectHereDoc => {
                                let op = parser.advance();
                                redirects.push(parse_redirection(parser, Some(n), op)?);
                            }
                            _ => args.push(vec![WordPart::Literal(n.to_string())]),
                        }
                    }
                    Token::RedirectIn
                    | Token::RedirectOut
                    | Token::RedirectAppend
                    | Token::RedirectHereDoc => {
                        let op = parser.advance();
                        redirects.push(parse_redirection(parser, None, op)?);
                    }
                    _ => break,
                }
            }

            Ok(Node::Command(Command { name, args, redirects }))
        }

        // Step 9: LParen → Node::Subshell
        Token::LParen => {
            let body = parser.parse_expression(0)?;
            parser.expect(&Token::RParen).map_err(|_| ParseError::UnclosedSubshell)?;

            let mut redirects: Vec<Redirection> = Vec::new();
            loop {
                match parser.peek() {
                    Token::RedirectIn
                    | Token::RedirectOut
                    | Token::RedirectAppend
                    | Token::RedirectHereDoc => {
                        let op = parser.advance();
                        redirects.push(parse_redirection(parser, None, op)?);
                    }
                    _ => break,
                }
            }

            Ok(Node::Subshell(crate::ast::node::Subshell {
                body: Box::new(body),
                redirects,
                background: false,
            }))
        }

        Token::Eof => Err(ParseError::UnexpectedEof),
        other => Err(ParseError::UnexpectedToken(format!("{:?}", other))),
    }
}

/// Left denotation — what a token means BETWEEN two expressions.
///
/// Implemented per step:
///   Step 5 — Pipe                  → Node::Pipeline
///   Step 6 — And / Or              → Node::Logical
///   Step 7 — Sequence / Background → Node::Sequence / Node::Pipeline
pub fn led(
    parser: &mut Parser,
    left: Node,
    token: Token,
    right_bp: u8,
) -> Result<Node, ParseError> {
    match token {
        // Step 5: Pipe → Node::Pipeline
        Token::Pipe => {
            let right = parser.parse_expression(right_bp)?;
            let mut commands = match left {
                Node::Pipeline(p) => p.commands,
                other => vec![other],
            };
            commands.push(right);
            Ok(Node::Pipeline(Pipeline { commands, background: false }))
        }

        // Step 6: And / Or → Node::Logical
        Token::And | Token::Or => {
            let op = if token == Token::And { LogicalOp::And } else { LogicalOp::Or };
            let right = parser.parse_expression(right_bp)?;
            Ok(Node::Logical(Logical {
                left: Box::new(left),
                op,
                right: Box::new(right),
            }))
        }

        // Step 7: Sequence → Node::Sequence
        Token::Sequence => {
            let right = parser.parse_expression(right_bp)?;
            let mut commands = match left {
                Node::Sequence(s) => s.commands,
                other => vec![other],
            };
            commands.push(right);
            Ok(Node::Sequence(Sequence { commands }))
        }

        // Step 7: Background → wrap left as background pipeline, then sequence with right if more follows
        Token::Background => {
            let bg_node = Node::Pipeline(Pipeline {
                commands: match left {
                    Node::Pipeline(p) => p.commands,
                    other => vec![other],
                },
                background: true,
            });
            // If more tokens follow (like `;` does), parse the right side and sequence them.
            match parser.peek() {
                Token::Eof | Token::RParen | Token::Newline => Ok(bg_node),
                _ => {
                    let right = parser.parse_expression(right_bp)?;
                    let mut commands = match bg_node {
                        Node::Sequence(s) => s.commands,
                        other => vec![other],
                    };
                    commands.push(right);
                    Ok(Node::Sequence(Sequence { commands }))
                }
            }
        }

        other => Err(ParseError::UnexpectedToken(format!("{:?}", other))),
    }
}

/// Parses a single redirection after the operator token has been identified.
/// `fd`  — optional file descriptor prefix (e.g. `2` in `2>`).
/// `op`  — the redirect operator token already consumed by the caller.
fn parse_redirection(
    parser: &mut Parser,
    fd: Option<u32>,
    op: Token,
) -> Result<Redirection, ParseError> {
    let kind = match op {
        Token::RedirectIn      => RedirType::In,
        Token::RedirectOut     => RedirType::Out,
        Token::RedirectAppend  => RedirType::Append,
        Token::RedirectHereDoc => RedirType::HereDoc,
        _                      => return Err(ParseError::InvalidRedirection),
    };

    let target = match parser.advance() {
        Token::Word(parts) => parts,
        _                  => return Err(ParseError::InvalidRedirection),
    };

    Ok(Redirection { fd, kind, target })
}
