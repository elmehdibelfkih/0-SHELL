use zero_shell::ast::node::{Logical, Node, Pipeline, Sequence, Subshell};
use zero_shell::ast::command::Command;
use zero_shell::ast::operator::LogicalOp;
use zero_shell::ast::redirection::{RedirType, Redirection};
use zero_shell::lexer::token::WordPart;
use zero_shell::parser::parser::Parser;

// ── helpers ──────────────────────────────────────────────────────────────────

fn lit(s: &str) -> Vec<WordPart> {
    vec![WordPart::Literal(s.to_string())]
}

fn cmd(name: &str, args: &[&str]) -> Node {
    Node::Command(Command {
        name: lit(name),
        args: args.iter().map(|a| lit(a)).collect(),
        redirects: vec![],
    })
}

fn parse(input: &str) -> Node {
    Parser::new(input).parse().expect("parse failed")
}

// ── simple command ────────────────────────────────────────────────────────────

#[test]
fn test_simple_command_no_args() {
    assert_eq!(parse("ls"), cmd("ls", &[]));
}

#[test]
fn test_simple_command_with_args() {
    assert_eq!(parse("ls -l /tmp"), cmd("ls", &["-l", "/tmp"]));
}

#[test]
fn test_numeric_arg() {
    assert_eq!(parse("chmod 755 file"), cmd("chmod", &["755", "file"]));
}

// ── redirections ──────────────────────────────────────────────────────────────

#[test]
fn test_redirect_out() {
    let node = parse("ls > out.txt");
    assert_eq!(
        node,
        Node::Command(Command {
            name: lit("ls"),
            args: vec![],
            redirects: vec![Redirection {
                fd: None,
                kind: RedirType::Out,
                target: lit("out.txt"),
            }],
        })
    );
}

#[test]
fn test_redirect_in() {
    let node = parse("cat < in.txt");
    assert_eq!(
        node,
        Node::Command(Command {
            name: lit("cat"),
            args: vec![],
            redirects: vec![Redirection {
                fd: None,
                kind: RedirType::In,
                target: lit("in.txt"),
            }],
        })
    );
}

#[test]
fn test_redirect_append() {
    let node = parse("echo hi >> log.txt");
    assert_eq!(
        node,
        Node::Command(Command {
            name: lit("echo"),
            args: vec![lit("hi")],
            redirects: vec![Redirection {
                fd: None,
                kind: RedirType::Append,
                target: lit("log.txt"),
            }],
        })
    );
}

#[test]
fn test_redirect_heredoc() {
    let node = parse("cat << EOF");
    assert_eq!(
        node,
        Node::Command(Command {
            name: lit("cat"),
            args: vec![],
            redirects: vec![Redirection {
                fd: None,
                kind: RedirType::HereDoc,
                target: lit("EOF"),
            }],
        })
    );
}

#[test]
fn test_fd_prefixed_redirect() {
    let node = parse("cmd 2> err.txt");
    assert_eq!(
        node,
        Node::Command(Command {
            name: lit("cmd"),
            args: vec![],
            redirects: vec![Redirection {
                fd: Some(2),
                kind: RedirType::Out,
                target: lit("err.txt"),
            }],
        })
    );
}

#[test]
fn test_multiple_redirections() {
    let node = parse("cmd < in.txt > out.txt");
    assert_eq!(
        node,
        Node::Command(Command {
            name: lit("cmd"),
            args: vec![],
            redirects: vec![
                Redirection { fd: None, kind: RedirType::In,  target: lit("in.txt") },
                Redirection { fd: None, kind: RedirType::Out, target: lit("out.txt") },
            ],
        })
    );
}

// ── pipeline ──────────────────────────────────────────────────────────────────

#[test]
fn test_pipeline_two_commands() {
    assert_eq!(
        parse("ls | grep foo"),
        Node::Pipeline(Pipeline {
            commands: vec![cmd("ls", &[]), cmd("grep", &["foo"])],
            background: false,
        })
    );
}

#[test]
fn test_pipeline_three_commands_is_flat() {
    // a | b | c must produce a flat Pipeline([a, b, c]), not nested
    assert_eq!(
        parse("a | b | c"),
        Node::Pipeline(Pipeline {
            commands: vec![cmd("a", &[]), cmd("b", &[]), cmd("c", &[])],
            background: false,
        })
    );
}

// ── logical ───────────────────────────────────────────────────────────────────

#[test]
fn test_logical_and() {
    assert_eq!(
        parse("make && echo done"),
        Node::Logical(Logical {
            left: Box::new(cmd("make", &[])),
            op: LogicalOp::And,
            right: Box::new(cmd("echo", &["done"])),
        })
    );
}

#[test]
fn test_logical_or() {
    assert_eq!(
        parse("cmd || fallback"),
        Node::Logical(Logical {
            left: Box::new(cmd("cmd", &[])),
            op: LogicalOp::Or,
            right: Box::new(cmd("fallback", &[])),
        })
    );
}

// ── sequence ──────────────────────────────────────────────────────────────────

#[test]
fn test_sequence_two_commands() {
    assert_eq!(
        parse("echo a ; echo b"),
        Node::Sequence(Sequence {
            commands: vec![cmd("echo", &["a"]), cmd("echo", &["b"])],
        })
    );
}

#[test]
fn test_sequence_three_commands_is_flat() {
    assert_eq!(
        parse("a ; b ; c"),
        Node::Sequence(Sequence {
            commands: vec![cmd("a", &[]), cmd("b", &[]), cmd("c", &[])],
        })
    );
}

// ── background ────────────────────────────────────────────────────────────────

#[test]
fn test_background_single_command() {
    assert_eq!(
        parse("sleep 10 &"),
        Node::Pipeline(Pipeline {
            commands: vec![cmd("sleep", &["10"])],
            background: true,
        })
    );
}

#[test]
fn test_background_pipeline() {
    assert_eq!(
        parse("cat file | grep foo &"),
        Node::Pipeline(Pipeline {
            commands: vec![cmd("cat", &["file"]), cmd("grep", &["foo"])],
            background: true,
        })
    );
}

// ── subshell ──────────────────────────────────────────────────────────────────

#[test]
fn test_subshell_simple() {
    assert_eq!(
        parse("(ls)"),
        Node::Subshell(Subshell {
            body: Box::new(cmd("ls", &[])),
            redirects: vec![],
            background: false,
        })
    );
}

#[test]
fn test_subshell_with_redirect() {
    assert_eq!(
        parse("(ls) > out.txt"),
        Node::Subshell(Subshell {
            body: Box::new(cmd("ls", &[])),
            redirects: vec![Redirection {
                fd: None,
                kind: RedirType::Out,
                target: lit("out.txt"),
            }],
            background: false,
        })
    );
}

#[test]
fn test_subshell_with_sequence_body() {
    assert_eq!(
        parse("(echo a ; echo b)"),
        Node::Subshell(Subshell {
            body: Box::new(Node::Sequence(Sequence {
                commands: vec![cmd("echo", &["a"]), cmd("echo", &["b"])],
            })),
            redirects: vec![],
            background: false,
        })
    );
}

// ── precedence ────────────────────────────────────────────────────────────────

#[test]
fn test_pipe_binds_tighter_than_and() {
    // a | b && c  must parse as  (a | b) && c
    assert_eq!(
        parse("a | b && c"),
        Node::Logical(Logical {
            left: Box::new(Node::Pipeline(Pipeline {
                commands: vec![cmd("a", &[]), cmd("b", &[])],
                background: false,
            })),
            op: LogicalOp::And,
            right: Box::new(cmd("c", &[])),
        })
    );
}

#[test]
fn test_and_binds_tighter_than_sequence() {
    // a && b ; c  must parse as  (a && b) ; c
    assert_eq!(
        parse("a && b ; c"),
        Node::Sequence(Sequence {
            commands: vec![
                Node::Logical(Logical {
                    left: Box::new(cmd("a", &[])),
                    op: LogicalOp::And,
                    right: Box::new(cmd("b", &[])),
                }),
                cmd("c", &[]),
            ],
        })
    );
}

#[test]
fn test_pipe_binds_tighter_than_or() {
    // a | b || c  must parse as  (a | b) || c
    assert_eq!(
        parse("a | b || c"),
        Node::Logical(Logical {
            left: Box::new(Node::Pipeline(Pipeline {
                commands: vec![cmd("a", &[]), cmd("b", &[])],
                background: false,
            })),
            op: LogicalOp::Or,
            right: Box::new(cmd("c", &[])),
        })
    );
}

// ── error cases ───────────────────────────────────────────────────────────────

#[test]
fn test_error_unclosed_subshell() {
    let result = Parser::new("(ls").parse();
    assert!(result.is_err());
}

#[test]
fn test_error_redirect_missing_target() {
    let result = Parser::new("ls >").parse();
    assert!(result.is_err());
}

#[test]
fn test_error_empty_input() {
    let result = Parser::new("").parse();
    assert!(result.is_err());
}
