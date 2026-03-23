
#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Illegal,
    Eof,
    Word(String),
    String(String),
    Number(u32),
    Pipe,
    And,
    Or,
    Sequence,
    Background,
    RedirectIn,
    RedirectOut,
    RedirectAppend,
    RedirectHereDoc,
    LParen,
    RParen,
    Newline,
}
