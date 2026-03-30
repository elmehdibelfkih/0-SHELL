use crate::ast::node::{
    Assign, Command, Logical, LogicalOp, Node, Pipeline, RedirType, Redirection, Sequence,
};
use crate::error::parse_error::ParseError;
use crate::lexer::token::{Token, WordPart};
use crate::parser::parser::Parser;

pub fn nud(parser: &mut Parser, token: Token) -> Result<Node, ParseError> {
    match token {
        Token::Assign { name, value } => Ok(Node::Assign(Assign { name, value })),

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
                    Token::Assign { .. } => {
                        if let Token::Assign { name, value } = parser.advance() {
                            let mut parts = vec![WordPart::Literal(format!("{}=", name))];
                            parts.extend(value);
                            args.push(parts);
                        }
                    }
                    Token::Number(n) => {
                        let n = *n;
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

            Ok(Node::Command(Command {
                name,
                args,
                redirects,
            }))
        }

        Token::LParen => {
            let body = parser.parse_expression(0)?;
            parser
                .expect(&Token::RParen)
                .map_err(|_| ParseError::UnclosedSubshell)?;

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

pub fn led(
    parser: &mut Parser,
    left: Node,
    token: Token,
    right_bp: u8,
) -> Result<Node, ParseError> {
    match token {
        Token::Pipe => {
            let right = parser.parse_expression(right_bp)?;
            let mut commands = match left {
                Node::Pipeline(p) => p.commands,
                other => vec![other],
            };
            commands.push(right);
            Ok(Node::Pipeline(Pipeline {
                commands,
                background: false,
            }))
        }

        Token::And | Token::Or => {
            let op = if token == Token::And {
                LogicalOp::And
            } else {
                LogicalOp::Or
            };
            let right = parser.parse_expression(right_bp)?;
            Ok(Node::Logical(Logical {
                left: Box::new(left),
                op,
                right: Box::new(right),
            }))
        }

        Token::Sequence | Token::Background => {
            let is_bg: bool = token == Token::Background;
            let mut commands: Vec<Node> = match left {
                Node::Sequence(s) => s.commands,
                other => vec![other],
            };
            if is_bg {
                if let Some(last) = commands.last_mut() {
                    let node = std::mem::replace(
                        last,
                        Node::Command(Command {
                            name: vec![],
                            args: vec![],
                            redirects: vec![],
                        }),
                    );
                    *last = Node::Pipeline(Pipeline {
                        commands: match node {
                            Node::Pipeline(p) => p.commands,
                            other => vec![other],
                        },
                        background: true,
                    });
                }
            }
            match parser.peek() {
                Token::Eof | Token::RParen | Token::Newline => {
                    if commands.len() == 1 {
                        Ok(commands.remove(0))
                    } else {
                        Ok(Node::Sequence(Sequence { commands }))
                    }
                }
                _ => {
                    let right = parser.parse_expression(right_bp)?;
                    match right {
                        Node::Sequence(s) => commands.extend(s.commands),
                        other => commands.push(other),
                    }
                    Ok(Node::Sequence(Sequence { commands }))
                }
            }
        }
        other => Err(ParseError::UnexpectedToken(format!("{:?}", other))),
    }
}

fn parse_redirection(
    parser: &mut Parser,
    fd: Option<u32>,
    op: Token,
) -> Result<Redirection, ParseError> {
    let kind = match op {
        Token::RedirectIn => RedirType::In,
        Token::RedirectOut => RedirType::Out,
        Token::RedirectAppend => RedirType::Append,
        Token::RedirectHereDoc => RedirType::HereDoc,
        _ => return Err(ParseError::InvalidRedirection),
    };

    let target = match parser.advance() {
        Token::Word(parts) => parts,
        _ => return Err(ParseError::InvalidRedirection),
    };

    Ok(Redirection { fd, kind, target })
}
