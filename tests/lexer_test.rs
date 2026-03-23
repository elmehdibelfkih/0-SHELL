use zero_shell::lexer::{lexer::Lexer, token::Token};

#[test]
fn test_next_token() {
    let input = r#"ls -l > "output file.txt" && cat < 'input file' | grep foo; echo &
"#;

    let expected_tokens = vec![
        Token::Word("ls".into()),
        Token::Word("-l".into()),
        Token::RedirectOut,
        Token::String("output file.txt".into()),
        Token::And,
        Token::Word("cat".into()),
        Token::RedirectIn,
        Token::String("input file".into()),
        Token::Pipe,
        Token::Word("grep".into()),
        Token::Word("foo".into()),
        Token::Sequence,
        Token::Word("echo".into()),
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
