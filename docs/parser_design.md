# Parser Design for 0-shell

## 1. Purpose

This document defines the **parser** for 0-shell. The parser consumes the token stream produced by the lexer and builds the Abstract Syntax Tree (AST) that the executor will walk.

This document is a **design contract**: implementation must follow it.

Goals:
- Correct operator precedence
- Clean separation between parsing stages
- One-to-one mapping from grammar rules to AST nodes
- Deterministic error reporting

Non-goals:
- Error recovery
- Incremental parsing
- Macro or alias expansion (happens after parsing)

---

## 2. Parsing Strategy

The parser uses **Pratt parsing**, also known as top-down operator precedence parsing.

### 2.1 Core Idea

Every infix operator token carries a **binding power** — a numeric value that encodes its precedence. The parser calls `parse_expression(min_bp)` recursively and keeps consuming operators as long as their binding power exceeds `min_bp`. When it encounters an operator with lower or equal binding power it stops and returns the node built so far.

This handles the full shell precedence hierarchy without a grammar rule per level.

### 2.2 Token Roles

Every token plays one of two roles depending on its position in the input:

| Role | Term | Position | Examples |
|------|------|----------|---------|
| Starts an expression | **nud** (null denotation) | First token of an expression | `Word`, `(` |
| Extends an expression | **led** (left denotation) | Between two expressions | `\|`, `&&`, `\|\|`, `;`, `&` |

A `Word` token is always a **nud** — it starts a command.
A `Pipe` token is always a **led** — it connects two commands.
Redirections are neither: they are parsed as part of the **nud** that builds a command.

---

## 3. File Layout

The parser lives in `src/parser/` and is split across three files, each with a single responsibility.

```
src/parser/
├── mod.rs          re-exports
├── precedence.rs   binding power table
├── grammar.rs      nud / led dispatch
└── parser.rs       Parser struct, token cursor, public API
```

**Dependency rule:** `grammar.rs` depends on `parser.rs` and `precedence.rs`. `parser.rs` depends on neither. `precedence.rs` depends on nothing.

---

## 4. Component Responsibilities

### 4.1 `precedence.rs`

**Responsibility:** assign a numeric binding power to every infix operator token.

**Must NOT:** construct AST nodes, consume tokens, or contain any logic.

This file exposes one function:

```rust
pub fn infix_binding_power(token: &Token) -> Option<(u8, u8)>
```

Returns `(left_bp, right_bp)` for infix operators, `None` for tokens that cannot appear between two expressions.

All shell operators are **left-associative**, so `right_bp = left_bp + 1` in every case.

| Token | Left BP | Right BP |
|-------|---------|----------|
| `Sequence` `;` | 10 | 11 |
| `Background` `&` | 10 | 11 |
| `And` `&&` | 20 | 21 |
| `Or` `\|\|` | 20 | 21 |
| `Pipe` `\|` | 30 | 31 |

Redirections and subshells are not infix operators and do not appear in this table.

---

### 4.2 `parser.rs`

**Responsibility:** own the token buffer, provide the cursor interface, drive the Pratt loop, expose the public `parse()` entry point.

**Must NOT:** construct AST nodes directly. All node construction happens in `grammar.rs`.

#### Struct

```rust
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}
```

The parser collects all tokens from the lexer into a `Vec<Token>` at construction time. This makes lookahead trivial — it is plain index arithmetic with no iterator state.

#### Methods

| Method | Responsibility |
|--------|---------------|
| `new(input: &str) -> Self` | Run the lexer, collect tokens into `Vec<Token>`, set `pos = 0` |
| `parse() -> Result<Node, ParseError>` | Public entry point — calls `parse_expression(0)` |
| `parse_expression(min_bp: u8) -> Result<Node, ParseError>` | The Pratt loop |
| `peek() -> &Token` | Return current token without consuming |
| `advance() -> Token` | Consume and return current token |
| `expect(kind: &Token) -> Result<(), ParseError>` | Consume a specific token or return `UnexpectedToken` |

#### The Pratt Loop

```
parse_expression(min_bp):
  1. token  ← advance()
  2. left   ← nud(token)
  3. loop:
       a. op ← peek()
       b. (left_bp, right_bp) ← infix_binding_power(op)  or break
       c. if left_bp <= min_bp → break
       d. advance()
       e. left ← led(left, op, right_bp)
  4. return left
```

This loop is the entire parser. Every other function feeds into it.

---

### 4.3 `grammar.rs`

**Responsibility:** define what each token means when it starts an expression (nud) or extends one (led). This is where all AST nodes are constructed.

**Must NOT:** own the token buffer or drive the main loop. It receives a `&mut Parser` and calls cursor methods on it.

#### `nud` — token at the start of an expression

```rust
pub fn nud(parser: &mut Parser, token: Token) -> Result<Node, ParseError>
```

| Token | Action |
|-------|--------|
| `Word(parts)` | Parse a full simple command: `parts` become `name`. Loop consuming further `Word` tokens as `args` and redirect operators as `redirects`. Return `Node::Command`. |
| `Number(n)` | Only valid as an fd prefix before a redirect operator (e.g. `2>`). Peek at the next token — if it is a redirect operator, parse the redirection with fd `n` and attach it to the following command. Otherwise return `ParseError::UnexpectedToken`. |
| `LParen` | Parse a subshell: call `parse_expression(0)` recursively, then `expect(RParen)`. Collect any trailing redirections. Return `Node::Subshell`. |
| `Eof` / anything else | `ParseError::UnexpectedToken` |

#### `led` — token between two expressions

```rust
pub fn led(parser: &mut Parser, left: Node, token: Token, right_bp: u8) -> Result<Node, ParseError>
```

| Token | Action |
|-------|--------|
| `Pipe` | Call `parse_expression(right_bp)` to get the right side. If `left` is already a `Pipeline`, push the new command into its `commands` vec. Otherwise create a new `Node::Pipeline { commands: [left, right], background: false }`. |
| `And` | Call `parse_expression(right_bp)`. Return `Node::Logical { left, op: And, right }`. |
| `Or` | Call `parse_expression(right_bp)`. Return `Node::Logical { left, op: Or, right }`. |
| `Sequence` | Call `parse_expression(right_bp)`. If `left` is already a `Sequence`, push the new node into its `commands` vec. Otherwise create a new `Node::Sequence { commands: [left, right] }`. |
| `Background` | Mark `left` as background. If `left` is a `Pipeline`, set `background: true`. If `left` is a `Command`, wrap it in `Node::Pipeline { commands: [left], background: true }`. |
| anything else | `ParseError::UnexpectedToken` |

---

## 5. Redirection Parsing

Redirections are not infix operators. They are parsed **inside `nud`** as part of building a `Command` or `Subshell`, and attached to the node's `redirects` field.

A helper in `grammar.rs`:

```rust
fn parse_redirection(parser: &mut Parser, fd: Option<u32>, op: Token) -> Result<Redirection, ParseError>
```

Steps:
1. Receive the redirect operator token and optional fd number.
2. Call `parser.advance()` to consume the target word.
3. If the next token is not a `Word`, return `ParseError::InvalidRedirection`.
4. Map the operator token to `RedirType`:

| Token | RedirType |
|-------|-----------|
| `RedirectIn` | `RedirType::In` |
| `RedirectOut` | `RedirType::Out` |
| `RedirectAppend` | `RedirType::Append` |
| `RedirectHereDoc` | `RedirType::HereDoc` |

5. Return `Redirection { fd, kind, target }`.

---

## 6. Error Handling

All parse functions return `Result<Node, ParseError>`. The `ParseError` enum lives in `src/error/parse_error.rs`.

| Variant | When |
|---------|------|
| `UnexpectedToken(String)` | A token appears where it cannot start or extend an expression |
| `InvalidRedirection` | A redirect operator is not followed by a `Word` |
| `UnclosedSubshell` | `(` is opened but `)` is never found before `Eof` |
| `UnexpectedEof` | Input ends while an expression is incomplete |

Rules:
- The parser **never recovers silently**.
- On the first error it stops and returns `Err`.
- The shell loop catches the error, prints it, and prompts again without crashing.

---

## 7. Data Flow

```
input: &str
    │
    ▼
Lexer::new(input)
    │  produces
    ▼
Vec<Token>
    │
    ▼
Parser::new(tokens)
    │
    ▼
parse_expression(min_bp = 0)
    │
    ├── nud(Word)     → parse_command()  → Node::Command
    ├── nud(LParen)   → parse_subshell() → Node::Subshell
    │
    ├── led(Pipe)     →                  → Node::Pipeline
    ├── led(And / Or) →                  → Node::Logical
    └── led(Sequence) →                  → Node::Sequence
    │
    ▼
Node  (root of the AST)
```

---

## 8. Build Order

Each step is independently testable. Build in this order:

| Step | File | What to build |
|------|------|---------------|
| 1 | `precedence.rs` | `infix_binding_power` table |
| 2 | `parser.rs` | `Parser` struct and cursor methods (`peek`, `advance`, `expect`) |
| 3 | `parser.rs` | `parse_expression` Pratt loop (stub nud/led) |
| 4 | `grammar.rs` | `nud` for `Word` → `Node::Command`, no redirections yet |
| 5 | `grammar.rs` | `led` for `Pipe` → `Node::Pipeline` |
| 6 | `grammar.rs` | `led` for `And` / `Or` → `Node::Logical` |
| 7 | `grammar.rs` | `led` for `Sequence` / `Background` → `Node::Sequence` |
| 8 | `grammar.rs` | Redirection parsing inside `nud` |
| 9 | `grammar.rs` | `nud` for `LParen` → `Node::Subshell` |
| 10 | `error/parse_error.rs` | Add missing error variants as each step requires them |

After step 4 you can parse `ls -l`.
After step 5 you can parse `ls | grep foo`.
After step 7 you can parse `make && echo done ; exit`.

---

## 9. Invariants

- The parser never calls the executor.
- The parser never modifies the lexer output — it only reads tokens.
- Every `Ok` result is a valid, fully-formed AST node.
- Every `Err` result carries enough context to print a useful message.
- The `Parser` struct is the sole owner of the token buffer.
- Grammar changes require a corresponding AST update before the parser is changed.

---

## 10. Deferred (Not Implemented Yet)

- Variable assignment (`VAR=value`)
- Command substitution (`$(...)`)
- Globbing (`*`, `?`, `[]`)
- Here-document body parsing
- Arithmetic expansion (`$((...))`)
