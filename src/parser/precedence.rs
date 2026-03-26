use crate::lexer::token::Token;

pub fn infix_binding_power(token: &Token) -> Option<(u8, u8)> {
    match token {
        Token::Sequence   => Some((10, 11)),
        Token::Background => Some((15, 16)),
        Token::And | Token::Or             => Some((20, 21)),
        Token::Pipe                        => Some((30, 31)),
        _                                  => None,
    }
}
