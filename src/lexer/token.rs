#[derive(Debug, PartialEq, Clone)]
pub enum WordPart {
    Literal(String),
    SingleQuoted(String),
    DoubleQuoted(String),
    Variable(String),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Illegal,
    Eof,
    Word(Vec<WordPart>),
    Number(u32),
    Assign { name: String, value: Vec<WordPart> },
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
