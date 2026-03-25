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
