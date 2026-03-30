use crate::lexer::token::WordPart;
use std::fmt;

// ── Redirection ───────────────────────────────────────────────────────────────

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

// ── Node types ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct Assign {
    pub name: String,
    pub value: Vec<WordPart>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Assign(Assign),
    Command(Command),
    Pipeline(Pipeline),
    Logical(Logical),
    Sequence(Sequence),
    Subshell(Subshell),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Command {
    pub name: Vec<WordPart>,
    pub args: Vec<Vec<WordPart>>,
    pub redirects: Vec<Redirection>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pipeline {
    pub commands: Vec<Node>,
    pub background: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum LogicalOp {
    And,
    Or,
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

// ── Display ───────────────────────────────────────────────────────────────────

fn fmt_word(parts: &[WordPart]) -> String {
    parts
        .iter()
        .map(|p| match p {
            WordPart::Literal(s) => s.clone(),
            WordPart::SingleQuoted(s) => format!("'{}'", s),
            WordPart::DoubleQuoted(s) => format!("\"{}\"", s),
            WordPart::Variable(s) => format!("${}", s),
        })
        .collect::<Vec<_>>()
        .join("")
}

fn fmt_redirect(r: &Redirection) -> String {
    let fd = r.fd.map(|n| n.to_string()).unwrap_or_default();
    let op = match r.kind {
        RedirType::In => "<",
        RedirType::Out => ">",
        RedirType::Append => ">>",
        RedirType::HereDoc => "<<",
    };
    format!("{}{} {}", fd, op, fmt_word(&r.target))
}

fn print_tree(
    node: &Node,
    prefix: &str,
    connector: &str,
    f: &mut fmt::Formatter<'_>,
) -> fmt::Result {
    let trunk = match connector {
        "" => "",
        "└── " => "    ",
        _ => "│   ",
    };
    let child_pfx = format!("{}{}", prefix, trunk);

    match node {
        Node::Assign(a) => {
            writeln!(
                f,
                "{}{}Assign: {}={}",
                prefix,
                connector,
                a.name,
                fmt_word(&a.value)
            )
        }

        Node::Command(c) => {
            writeln!(f, "{}{}Command: {}", prefix, connector, fmt_word(&c.name))?;
            let total = c.args.len() + c.redirects.len();
            let mut idx = 0;
            for arg in &c.args {
                idx += 1;
                let branch = if idx == total {
                    "└── "
                } else {
                    "├── "
                };
                writeln!(f, "{}{}arg: {}", child_pfx, branch, fmt_word(arg))?;
            }
            for r in &c.redirects {
                idx += 1;
                let branch = if idx == total {
                    "└── "
                } else {
                    "├── "
                };
                writeln!(f, "{}{}redir: {}", child_pfx, branch, fmt_redirect(r))?;
            }
            Ok(())
        }

        Node::Pipeline(p) => {
            let label = if p.background {
                "Pipeline [background]"
            } else {
                "Pipeline"
            };
            writeln!(f, "{}{}{}", prefix, connector, label)?;
            let count = p.commands.len();
            for (i, cmd) in p.commands.iter().enumerate() {
                let last = i + 1 == count;
                let branch = if last { "└── " } else { "├── " };
                print_tree(cmd, &child_pfx, branch, f)?;
            }
            Ok(())
        }

        Node::Logical(l) => {
            let op = match l.op {
                LogicalOp::And => "&&",
                LogicalOp::Or => "||",
            };
            writeln!(f, "{}{}Logical: {}", prefix, connector, op)?;
            print_tree(&l.left, &child_pfx, "├── ", f)?;
            print_tree(&l.right, &child_pfx, "└── ", f)
        }

        Node::Sequence(s) => {
            writeln!(f, "{}{}Sequence", prefix, connector)?;
            let count = s.commands.len();
            for (i, cmd) in s.commands.iter().enumerate() {
                let last = i + 1 == count;
                let branch = if last { "└── " } else { "├── " };
                print_tree(cmd, &child_pfx, branch, f)?;
            }
            Ok(())
        }

        Node::Subshell(s) => {
            let label = if s.background {
                "Subshell [background]"
            } else {
                "Subshell"
            };
            writeln!(f, "{}{}{}", prefix, connector, label)?;
            let has_redirs = !s.redirects.is_empty();
            let body_branch = if has_redirs {
                "├── "
            } else {
                "└── "
            };
            print_tree(&s.body, &child_pfx, body_branch, f)?;
            let count = s.redirects.len();
            for (i, r) in s.redirects.iter().enumerate() {
                let last = i + 1 == count;
                let branch = if last { "└── " } else { "├── " };
                writeln!(f, "{}{}redir: {}", child_pfx, branch, fmt_redirect(r))?;
            }
            Ok(())
        }
    }
}

impl fmt::Display for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        print_tree(self, "", "", f)
    }
}
