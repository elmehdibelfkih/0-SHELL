# Shell Grammar

## 1. Scope
This grammar defines the *user-facing language* of the shell. It is intentionally smaller than POSIX sh but structurally compatible.

Goals:
- Deterministic parsing
- Clear operator precedence
- One-to-one mapping to AST nodes

Non-goals:
- Full POSIX compliance
- Shell scripting (for now)

---

## 2. Lexical Elements (Tokens)

### 2.1 Basic Tokens
- WORD            : `Token::Word(Vec<WordPart>)` — one word, possibly mixing literals, quoted sections, and variables
- NUMBER          : `Token::Number(u32)` — standalone numeric literal (used for fd redirections)

### 2.2 Operators
- PIPE            : `|`
- AND             : `&&`
- OR              : `||`
- SEQUENCE        : `;`
- BACKGROUND      : `&`

### 2.3 Redirections
- REDIR_IN        : `<`
- REDIR_OUT       : `>`
- REDIR_APPEND   : `>>`
- REDIR_HEREDOC  : `<<`

### 2.4 Grouping
- LPAREN          : `(`
- RPAREN          : `)`

### 2.5 Newlines
- NEWLINE         : `\n`

---

## 3. High-Level Grammar (EBNF)

```
input        ::= line | line NEWLINE input
line         ::= list

list         ::= and_or (SEQUENCE and_or)*

and_or       ::= pipeline ((AND | OR) pipeline)*

pipeline     ::= command (PIPE command)*

command      ::= simple_command
               | subshell

simple_command ::= prefix* WORD suffix*

prefix       ::= redirection
suffix       ::= WORD | redirection

subshell     ::= LPAREN list RPAREN

redirection  ::= [NUMBER] (REDIR_IN | REDIR_OUT | REDIR_APPEND | REDIR_HEREDOC) WORD
```

---

## 4. Operator Precedence (Highest → Lowest)

| Level | Operator | Meaning |
|-----:|---------|--------|
| 1 | `()` | Subshell grouping |
| 2 | Redirections | I/O binding |
| 3 | `|` | Pipeline |
| 4 | `&&`, `||` | Logical execution |
| 5 | `;`, `&` | Sequencing / background |

---

## 5. Grammar → AST Mapping

| Grammar Rule | AST Node |
|------------|---------|
| list | Node::Sequence |
| and_or | Node::Logical |
| pipeline | Node::Pipeline |
| simple_command | Node::Command |
| redirection | Node::Redirection |
| subshell | Node::Subshell |

---

## 6. Error Rules

- Unexpected token → `ParseError::UnexpectedToken`
- Missing WORD after redirection → `ParseError::InvalidRedirection`
- Unclosed parentheses → `ParseError::UnclosedSubshell`

Parser must:
- Fail fast
- Never recover silently
- Always produce either AST or error

---

## 7. Design Constraints

- Grammar must be LL(1)-friendly
- No context-sensitive parsing
- Expansion (variables, globbing) happens *after parsing*

---

## 8. Deferred (Not Implemented Yet)

- Variable assignment
- Command substitution `$(...)`
- Globbing `* ? []`
- Here-doc body parsing

---

## 9. Invariants

- Every successful parse produces a valid AST
- Execution never inspects raw tokens
- Grammar changes require AST update

