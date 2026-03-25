use crate::ast::redirection::Redirection;
use crate::lexer::token::WordPart;

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub name: Vec<WordPart>,
    pub args: Vec<Vec<WordPart>>,
    pub redirects: Vec<Redirection>,
}
