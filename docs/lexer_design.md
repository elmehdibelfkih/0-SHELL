# Lexer Design

## 1. Overview

The lexer, also known as a scanner or tokenizer, is the first stage of the shell's frontend. Its primary responsibility is to convert a raw string of user input into a sequence of discrete tokens. These tokens represent the smallest meaningful units of the shell's grammar, such as keywords, operators, and literals.

The lexer operates without context, meaning it does not understand the grammar or the meaning of the token sequence. It simply performs a linear scan of the input and emits tokens as it recognizes them.

## 2. Core Responsibilities

- **Input:** A single `&str` representing a line of user input.
- **Output:** A `Vec<Token>` or an iterator that produces `Token`s.
- **Tokenization:** Identify and construct tokens based on the rules defined in `shell_grammar.md`.
- **Whitespace:** Skip insignificant whitespace (spaces and tabs) between tokens.
- **Error Handling:** Report unrecognized characters as lexical errors. For this initial version, we can panic or return a dedicated `Token::Illegal`.

## 3. Token Set

The lexer will produce tokens defined in `src/lexer/token.rs`. Based on the grammar, these will include:

### Literals
- `Token::Word(Vec<WordPart>)`: A word composed of one or more parts. A word can mix literals, quoted sections, and variables. Parts are:
  - `WordPart::Literal(String)` — unquoted text
  - `WordPart::SingleQuoted(String)` — `'...'`, no expansion
  - `WordPart::DoubleQuoted(String)` — `"..."`, variable expansion applies
  - `WordPart::Variable(String)` — `$VAR`
- `Token::Number(u32)`: A standalone numeric literal (used for fd redirections, e.g. `2>`).

### Operators
- `Token::Pipe`: `|`
- `Token::And`: `&&`
- `Token::Or`: `||`
- `Token::Sequence`: `;`
- `Token::Background`: `&`

### Redirections
- `Token::RedirectIn`: `<`
- `Token::RedirectOut`: `>`
- `Token::RedirectAppend`: `>>`
- `Token::RedirectHereDoc`: `<<`

### Grouping
- `Token::LParen`: `(`
- `Token::RParen`: `)`

### Control
- `Token::Newline`: `
`
- `Token::Eof`: Represents the end of the input string.

## 4. Implementation Strategy

The lexer can be implemented as a struct, say `Lexer`, that holds the input string and maintains its current position (an index or a character iterator).

```rust
pub struct Lexer<'a> {
    input: &'a str,
    position: usize,      // current position in input (points to current char)
    read_position: usize, // current reading position in input (after current char)
    ch: u8,               // current char under examination
}
```

### Key Methods:
- `new(input: &'a str) -> Self`: Constructor.
- `next_token() -> Token`: The main method. It reads the input and returns the next token.
- `read_char()`: Advances the lexer's position by one character.
- `peek_char()`: Looks at the next character in the input without advancing the position. This is crucial for distinguishing between single-character and two-character operators (e.g., `>` vs. `>>`).

### Tokenization Logic (`next_token`):

1.  **Skip Whitespace:** Consume any leading spaces or tabs.
2.  **Examine Current Character (`self.ch`):**
    - **Operators:** Use a `match` statement to handle single-character tokens (`|`, `;`, `&`, `(`, `)`). For multi-character tokens (`&&`, `||`, `>>`, `<<`), `peek_char()` is used to decide if it's a two-character token or a single-character one.
    - **Strings:** If `ch` is `'` or `"`, call a helper method `read_string()` that consumes characters until it finds the closing quote.
    - **Words/Numbers:** If `ch` is a letter or other valid "word" character, call a helper `read_identifier()` that consumes characters until it hits a whitespace or a special character. After reading, check if the result is a number and create a `Token::Number` or `Token::Word` accordingly.
    - **End of File:** If `ch` is `0` (or `None` if using an iterator), return `Token::Eof`.
    - **Illegal Character:** If the character doesn't start any known token, return `Token::Illegal`.

## 5. Example Walkthrough

Input: `ls -l | grep "foo"`

1.  `next_token()` skips no whitespace.
2.  Sees `l`, calls `read_word()`, consumes `ls`, returns `Token::Word([Literal("ls")])`.
3.  `next_token()` skips the space.
4.  Sees `-`, calls `read_word()`, consumes `-l`, returns `Token::Word([Literal("-l")])`.
5.  `next_token()` skips the space.
6.  Sees `|`, peeks ahead, it's not `|`, so returns `Token::Pipe`.
7.  `next_token()` skips the space.
8.  Sees `g`, calls `read_word()`, consumes `grep`, returns `Token::Word([Literal("grep")])`.
9.  `next_token()` skips the space.
10. Sees `"`, calls `read_word()` which handles the double-quote section, returns `Token::Word([DoubleQuoted("foo")])`.
11. `next_token()` sees the end of the input, returns `Token::Eof`.

This design provides a clear path for implementing the lexer. The next step would be to define the `Token` enum in `src/lexer/token.rs` and then implement the `Lexer` struct in `src/lexer/lexer.rs`.
