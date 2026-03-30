use zero_shell::lexer::{
    lexer::Lexer,
    token::{Token, WordPart},
};

#[test]
fn test_next_token() {
    let input = r#"ls -l > "output file.txt" && cat < 'input file' | grep foo; echo &
"#;

    let expected_tokens = vec![
        Token::Word(vec![WordPart::Literal("ls".into())]),
        Token::Word(vec![WordPart::Literal("-l".into())]),
        Token::RedirectOut,
        Token::Word(vec![WordPart::DoubleQuoted("output file.txt".into())]),
        Token::And,
        Token::Word(vec![WordPart::Literal("cat".into())]),
        Token::RedirectIn,
        Token::Word(vec![WordPart::SingleQuoted("input file".into())]),
        Token::Pipe,
        Token::Word(vec![WordPart::Literal("grep".into())]),
        Token::Word(vec![WordPart::Literal("foo".into())]),
        Token::Sequence,
        Token::Word(vec![WordPart::Literal("echo".into())]),
        Token::Background,
        Token::Newline,
        Token::Eof,
    ];

    let mut lexer = Lexer::new(input);

    for expected_token in expected_tokens {
        let actual_token = lexer.next_token();
        assert_eq!(
            actual_token, expected_token,
            "Token mismatch: expected {:?}, got {:?}",
            expected_token, actual_token
        );
    }
}

// ── assignment tokens ─────────────────────────────────────────────────────────

#[test]
fn test_assign_simple_literal() {
    // FOO=bar  →  Assign { name: "FOO", value: [Literal("bar")] }
    let mut lexer = Lexer::new("FOO=bar");
    assert_eq!(
        lexer.next_token(),
        Token::Assign {
            name: "FOO".into(),
            value: vec![WordPart::Literal("bar".into())],
        }
    );
    assert_eq!(lexer.next_token(), Token::Eof);
}

#[test]
fn test_assign_empty_value() {
    // FOO=  →  Assign { name: "FOO", value: [] }
    let mut lexer = Lexer::new("FOO=");
    assert_eq!(
        lexer.next_token(),
        Token::Assign {
            name: "FOO".into(),
            value: vec![]
        }
    );
}

#[test]
fn test_assign_value_with_variable() {
    // PATH=$HOME/bin  →  Assign { name: "PATH", value: [Literal(""), Variable("HOME"), Literal("/bin")] }
    // (empty literal before $ because after '=' the literal part is empty)
    let mut lexer = Lexer::new("PATH=$HOME/bin");
    let tok = lexer.next_token();
    if let Token::Assign { name, value } = tok {
        assert_eq!(name, "PATH");
        // value must contain Variable("HOME") and the trailing literal
        assert!(
            value
                .iter()
                .any(|p| p == &WordPart::Variable("HOME".into()))
        );
    } else {
        panic!("expected Token::Assign, got {:?}", tok);
    }
}

#[test]
fn test_assign_value_double_quoted() {
    // MSG="hello world"  →  Assign { name: "MSG", value: [DoubleQuoted("hello world")] }
    let mut lexer = Lexer::new("MSG=\"hello world\"");
    assert_eq!(
        lexer.next_token(),
        Token::Assign {
            name: "MSG".into(),
            value: vec![WordPart::DoubleQuoted("hello world".into())],
        }
    );
}

#[test]
fn test_assign_underscore_name() {
    // _VAR=1  →  valid identifier
    let mut lexer = Lexer::new("_VAR=1");
    assert!(matches!(lexer.next_token(), Token::Assign { .. }));
}

#[test]
fn test_assign_not_triggered_for_leading_digit() {
    // 1FOO=bar  →  NOT an assignment (starts with digit); treated as Word
    let mut lexer = Lexer::new("1FOO=bar");
    assert!(matches!(lexer.next_token(), Token::Word(_)));
}

#[test]
fn test_assign_followed_by_command() {
    // FOO=bar echo  →  Assign, then Word("echo")
    let mut lexer = Lexer::new("FOO=bar echo");
    assert!(matches!(lexer.next_token(), Token::Assign { .. }));
    assert_eq!(
        lexer.next_token(),
        Token::Word(vec![WordPart::Literal("echo".into())])
    );
}
