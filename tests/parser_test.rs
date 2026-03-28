use zero_shell::ast::node::{Assign, Command, Logical, LogicalOp, Node, Pipeline, RedirType, Redirection, Sequence, Subshell};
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

// ── background precedence (regression for the & scoping bug) ─────────────────

#[test]
fn test_background_binds_tighter_than_sequence() {
    // a ; b & c  must parse as  a ; (b &) ; c  — NOT  (a ; b) & c
    assert_eq!(
        parse("a ; b & c"),
        Node::Sequence(Sequence {
            commands: vec![
                cmd("a", &[]),
                Node::Sequence(Sequence {
                    commands: vec![
                        Node::Pipeline(Pipeline { commands: vec![cmd("b", &[])], background: true }),
                        cmd("c", &[]),
                    ],
                }),
            ],
        })
    );
}

#[test]
fn test_background_only_grabs_preceding_andor() {
    // ls | error | cat > mehdi ; fes && howa & l3id
    // must parse as:
    //   Sequence[
    //     Pipeline[ls, error, cat > mehdi],
    //     Sequence[
    //       Pipeline[background: Logical[fes && howa]],
    //       l3id
    //     ]
    //   ]
    assert_eq!(
        parse("ls | error | cat > mehdi ; fes && howa & l3id"),
        Node::Sequence(Sequence {
            commands: vec![
                Node::Pipeline(Pipeline {
                    commands: vec![
                        cmd("ls", &[]),
                        cmd("error", &[]),
                        Node::Command(Command {
                            name: lit("cat"),
                            args: vec![],
                            redirects: vec![Redirection {
                                fd: None,
                                kind: RedirType::Out,
                                target: lit("mehdi"),
                            }],
                        }),
                    ],
                    background: false,
                }),
                Node::Sequence(Sequence {
                    commands: vec![
                        Node::Pipeline(Pipeline {
                            commands: vec![
                                Node::Logical(Logical {
                                    left: Box::new(cmd("fes", &[])),
                                    op: LogicalOp::And,
                                    right: Box::new(cmd("howa", &[])),
                                }),
                            ],
                            background: true,
                        }),
                        cmd("l3id", &[]),
                    ],
                }),
            ],
        })
    );
}

#[test]
fn test_background_then_sequence() {
    // a & b ; c
    // & (bp15) grabs `a`, then parse_expression(10) returns `b` (stops at ; which is not >10)
    // Background led returns Sequence[(a &), b]
    // Outer loop sees ; (bp10 > 0), Sequence led flattens into Sequence[(a &), b, c]
    assert_eq!(
        parse("a & b ; c"),
        Node::Sequence(Sequence {
            commands: vec![
                Node::Pipeline(Pipeline { commands: vec![cmd("a", &[])], background: true }),
                cmd("b", &[]),
                cmd("c", &[]),
            ],
        })
    );
}

// ── word parts ────────────────────────────────────────────────────────────────

#[test]
fn test_single_quoted_arg() {
    assert_eq!(
        parse("echo 'hello world'"),
        Node::Command(Command {
            name: lit("echo"),
            args: vec![vec![WordPart::SingleQuoted("hello world".to_string())]],
            redirects: vec![],
        })
    );
}

#[test]
fn test_double_quoted_arg() {
    assert_eq!(
        parse("echo \"hello world\""),
        Node::Command(Command {
            name: lit("echo"),
            args: vec![vec![WordPart::DoubleQuoted("hello world".to_string())]],
            redirects: vec![],
        })
    );
}

#[test]
fn test_variable_arg() {
    assert_eq!(
        parse("echo $HOME"),
        Node::Command(Command {
            name: lit("echo"),
            args: vec![vec![WordPart::Variable("HOME".to_string())]],
            redirects: vec![],
        })
    );
}

#[test]
fn test_mixed_word_parts_in_arg() {
    // echo "hello"$USER  →  one arg with two parts: DoubleQuoted + Variable
    assert_eq!(
        parse("echo \"hello\"$USER"),
        Node::Command(Command {
            name: lit("echo"),
            args: vec![vec![
                WordPart::DoubleQuoted("hello".to_string()),
                WordPart::Variable("USER".to_string()),
            ]],
            redirects: vec![],
        })
    );
}

#[test]
fn test_variable_redirect_target() {
    // cat > $OUTFILE  — variable in redirect target
    assert_eq!(
        parse("cat > $OUTFILE"),
        Node::Command(Command {
            name: lit("cat"),
            args: vec![],
            redirects: vec![Redirection {
                fd: None,
                kind: RedirType::Out,
                target: vec![WordPart::Variable("OUTFILE".to_string())],
            }],
        })
    );
}

// ── complex real-world commands ───────────────────────────────────────────────

#[test]
fn test_pipeline_with_redirects_on_last() {
    // cat file | grep foo > out.txt
    assert_eq!(
        parse("cat file | grep foo > out.txt"),
        Node::Pipeline(Pipeline {
            commands: vec![
                cmd("cat", &["file"]),
                Node::Command(Command {
                    name: lit("grep"),
                    args: vec![lit("foo")],
                    redirects: vec![Redirection {
                        fd: None,
                        kind: RedirType::Out,
                        target: lit("out.txt"),
                    }],
                }),
            ],
            background: false,
        })
    );
}

#[test]
fn test_pipeline_with_stderr_redirect() {
    // cmd 2> err.txt | grep foo
    assert_eq!(
        parse("cmd 2> err.txt | grep foo"),
        Node::Pipeline(Pipeline {
            commands: vec![
                Node::Command(Command {
                    name: lit("cmd"),
                    args: vec![],
                    redirects: vec![Redirection {
                        fd: Some(2),
                        kind: RedirType::Out,
                        target: lit("err.txt"),
                    }],
                }),
                cmd("grep", &["foo"]),
            ],
            background: false,
        })
    );
}

#[test]
fn test_logical_chain_and_or() {
    // a && b || c  →  (a && b) || c  (left-associative, same precedence)
    assert_eq!(
        parse("a && b || c"),
        Node::Logical(Logical {
            left: Box::new(Node::Logical(Logical {
                left:  Box::new(cmd("a", &[])),
                op:    LogicalOp::And,
                right: Box::new(cmd("b", &[])),
            })),
            op:    LogicalOp::Or,
            right: Box::new(cmd("c", &[])),
        })
    );
}

#[test]
fn test_sequence_with_logical_and_pipeline() {
    // ls | grep foo && echo ok ; exit 1
    // pipe binds tightest → (ls | grep foo)
    // && next           → (ls | grep foo) && echo ok
    // ; last            → ((ls | grep foo) && echo ok) ; exit 1
    assert_eq!(
        parse("ls | grep foo && echo ok ; exit 1"),
        Node::Sequence(Sequence {
            commands: vec![
                Node::Logical(Logical {
                    left: Box::new(Node::Pipeline(Pipeline {
                        commands: vec![cmd("ls", &[]), cmd("grep", &["foo"])],
                        background: false,
                    })),
                    op: LogicalOp::And,
                    right: Box::new(cmd("echo", &["ok"])),
                }),
                cmd("exit", &["1"]),
            ],
        })
    );
}

#[test]
fn test_nested_subshell() {
    // ((ls))
    assert_eq!(
        parse("((ls))"),
        Node::Subshell(Subshell {
            body: Box::new(Node::Subshell(Subshell {
                body: Box::new(cmd("ls", &[])),
                redirects: vec![],
                background: false,
            })),
            redirects: vec![],
            background: false,
        })
    );
}

#[test]
fn test_subshell_background() {
    // (ls | grep foo) &
    assert_eq!(
        parse("(ls | grep foo) &"),
        Node::Pipeline(Pipeline {
            commands: vec![
                Node::Subshell(Subshell {
                    body: Box::new(Node::Pipeline(Pipeline {
                        commands: vec![cmd("ls", &[]), cmd("grep", &["foo"])],
                        background: false,
                    })),
                    redirects: vec![],
                    background: false,
                }),
            ],
            background: true,
        })
    );
}

#[test]
fn test_subshell_in_pipeline() {
    // (cd /tmp && ls) | grep foo
    assert_eq!(
        parse("(cd /tmp && ls) | grep foo"),
        Node::Pipeline(Pipeline {
            commands: vec![
                Node::Subshell(Subshell {
                    body: Box::new(Node::Logical(Logical {
                        left:  Box::new(cmd("cd", &["/tmp"])),
                        op:    LogicalOp::And,
                        right: Box::new(cmd("ls", &[])),
                    })),
                    redirects: vec![],
                    background: false,
                }),
                cmd("grep", &["foo"]),
            ],
            background: false,
        })
    );
}

// ── error variants ────────────────────────────────────────────────────────────

#[test]
fn test_error_pipe_at_start() {
    assert!(Parser::new("| ls").parse().is_err());
}

#[test]
fn test_error_pipe_at_end() {
    assert!(Parser::new("ls |").parse().is_err());
}

#[test]
fn test_error_double_pipe_operator() {
    // || at start is not valid
    assert!(Parser::new("|| ls").parse().is_err());
}

#[test]
fn test_error_and_at_start() {
    assert!(Parser::new("&& ls").parse().is_err());
}

#[test]
fn test_error_sequence_at_start() {
    assert!(Parser::new("; ls").parse().is_err());
}

#[test]
fn test_error_fd_redirect_missing_target() {
    assert!(Parser::new("cmd 2>").parse().is_err());
}

#[test]
fn test_error_unclosed_nested_subshell() {
    assert!(Parser::new("((ls)").parse().is_err());
}

// ── assignment ────────────────────────────────────────────────────────────────

#[test]
fn test_assign_simple() {
    assert_eq!(
        parse("FOO=bar"),
        Node::Assign(Assign {
            name: "FOO".into(),
            value: vec![WordPart::Literal("bar".into())],
        })
    );
}

#[test]
fn test_assign_empty_value() {
    assert_eq!(
        parse("FOO="),
        Node::Assign(Assign { name: "FOO".into(), value: vec![] })
    );
}

#[test]
fn test_assign_double_quoted_value() {
    assert_eq!(
        parse("MSG=\"hello world\""),
        Node::Assign(Assign {
            name: "MSG".into(),
            value: vec![WordPart::DoubleQuoted("hello world".into())],
        })
    );
}

#[test]
fn test_assign_single_quoted_value() {
    assert_eq!(
        parse("MSG='hello world'"),
        Node::Assign(Assign {
            name: "MSG".into(),
            value: vec![WordPart::SingleQuoted("hello world".into())],
        })
    );
}

#[test]
fn test_assign_variable_value() {
    assert_eq!(
        parse("PATH=$HOME"),
        Node::Assign(Assign {
            name: "PATH".into(),
            value: vec![WordPart::Variable("HOME".into())],
        })
    );
}

#[test]
fn test_assign_in_sequence() {
    assert_eq!(
        parse("FOO=bar ; echo hi"),
        Node::Sequence(Sequence {
            commands: vec![
                Node::Assign(Assign {
                    name: "FOO".into(),
                    value: vec![WordPart::Literal("bar".into())],
                }),
                cmd("echo", &["hi"]),
            ],
        })
    );
}

#[test]
fn test_assign_then_logical() {
    assert_eq!(
        parse("X=1 && echo ok"),
        Node::Logical(Logical {
            left: Box::new(Node::Assign(Assign {
                name: "X".into(),
                value: vec![WordPart::Literal("1".into())],
            })),
            op: LogicalOp::And,
            right: Box::new(cmd("echo", &["ok"])),
        })
    );
}
