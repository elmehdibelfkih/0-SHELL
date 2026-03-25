use crate::ast::command::Command;
use crate::ast::operator::LogicalOp;
use crate::ast::redirection::Redirection;

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Command(Command),
    Pipeline(Pipeline),
    Logical(Logical),
    Sequence(Sequence),
    Subshell(Subshell),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pipeline {
    pub commands: Vec<Node>,
    pub background: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Logical {
    pub left: Box<Node>,
    pub op: LogicalOp,
    pub right: Box<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sequence {
    pub commands: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Subshell {
    pub body: Box<Node>,
    pub redirects: Vec<Redirection>,
    pub background: bool,
}
