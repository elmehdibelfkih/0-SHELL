use crate::lexer::token::WordPart;

#[derive(Debug, Clone, PartialEq)]
pub enum RedirType {
    In,
    Out,
    Append,
    HereDoc,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Redirection {
    pub fd: Option<u32>,
    pub kind: RedirType,
    pub target: Vec<WordPart>,
}
