# AST Nodes Design for 0-shell

## 1. Purpose
This document defines the **Abstract Syntax Tree (AST)** nodes for 0-shell. Each node represents a semantic unit from the shell grammar and maps directly to execution behavior.

The AST is pure data: it must contain no logic, no syscalls, and no side-effects.

**Status: ✅ Implemented** — `src/ast/node.rs`

---

## 2. File Structure

```
src/ast/
├── mod.rs      re-exports all types flat
└── node.rs     all types: RedirType, Redirection, Command, LogicalOp,
                            Node, Pipeline, Logical, Sequence, Subshell,
                            Display impl
```

All types are re-exported from `crate::ast` so callers write `use crate::ast::Node` not `use crate::ast::node::Node`.

---

## 2. Node Overview

| Node | Description |
|------|-------------|
| Node::Command | Represents a simple command (built-in or external) |
| Node::Pipeline | Sequence of commands connected by `\|` |
| Node::Logical | Logical operations: `&&` or `\|\|` |
| Node::Sequence | Sequential execution separated by `;` |
| Node::Subshell | Subshell `( ... )` |

---

## 3. Node Structures (Rust-style)

### 3.1 Command Node
```rust
pub struct Command {
    pub name: Vec<WordPart>,      // command name (may contain variables, quotes)
    pub args: Vec<Vec<WordPart>>, // command arguments
    pub redirects: Vec<Redirection>,
}
```

### 3.2 Pipeline Node
```rust
pub struct Pipeline {
    pub commands: Vec<Node>,      // list of commands or subshells
    pub background: bool,         // true if ending with '&'
}
```

### 3.3 Logical Node
```rust
pub enum LogicalOp { And, Or }

pub struct Logical {
    pub left: Box<Node>,
    pub op: LogicalOp,
    pub right: Box<Node>,
}
```

### 3.4 Sequence Node
```rust
pub struct Sequence {
    pub commands: Vec<Node>,      // sequential commands separated by ';'
}
```

### 3.5 Redirection Node
```rust
pub enum RedirType { In, Out, Append, HereDoc }

pub struct Redirection {
    pub fd: Option<u32>,          // file descriptor (default 0/1)
    pub kind: RedirType,
    pub target: Vec<WordPart>,    // filename or heredoc delimiter (may contain variables)
}
```

### 3.6 Subshell Node
```rust
pub struct Subshell {
    pub body: Box<Node>,          // nested command structure
    pub redirects: Vec<Redirection>,
    pub background: bool,         // true if ending with '&'
}
```

---

## 4. AST Node Composition Rules
- `Pipeline` can contain only `Command` or `Subshell` nodes.
- `Logical` left/right can be any executable node (`Command`, `Pipeline`, `Subshell`, `Logical`).
- `Sequence` contains any executable nodes.
- `Redirection` is always attached to `Command` or `Subshell`.
- `Subshell` can contain `Sequence` or `Logical`.

---

## 5. Invariants
1. **Purity:** AST nodes contain no execution logic.
2. **Completeness:** Every grammar construct has a corresponding AST node.
3. **Hierarchy:** Nested nodes represent nested shell constructs.
4. **Ownership:** Nodes use `Box` for heap allocation of recursive structures to satisfy Rust ownership.

---

## 6. Examples
### 6.1 Simple command
```text
ls -l > out.txt
```
AST:
```
Command {
    name: [Literal("ls")],
    args: [[Literal("-l")]],
    redirects: [Redirection { fd: Some(1), kind: Out, target: [Literal("out.txt")] }]
}
```

### 6.2 Pipeline
```text
cat file.txt | grep foo
```
AST:
```
Pipeline {
    commands: [
        Command { name: [Literal("cat")], args: [[Literal("file.txt")]], redirects: [] },
        Command { name: [Literal("grep")], args: [[Literal("foo")]], redirects: [] },
    ],
    background: false
}
```

### 6.3 Logical
```text
make && echo done
```
AST:
```
Logical {
    left: Command { name: [Literal("make")], args: [], redirects: [] },
    op: And,
    right: Command { name: [Literal("echo")], args: [[Literal("done")]], redirects: [] }
}
```

---

## 7. Word Representation
All word-like fields (`name`, `args`, `target`) use `Vec<WordPart>` instead of `String`.
This preserves quoting and variable information through parsing so the executor can expand them correctly.

```rust
pub enum WordPart {
    Literal(String),        // unquoted literal text
    SingleQuoted(String),   // '...' — no expansion
    DoubleQuoted(String),   // "..." — variable expansion applies
    Variable(String),       // $VAR
}
```

---

## 8. Future Extensions
- Command substitution nodes `$(...)`
- Here-document body nodes
- Support for job control nodes

---

## 9. Summary
The AST defines the **semantic structure of the shell input**.  
- Each node is typed  
- Maps directly to execution logic  
- Ensures parsing and execution are decoupled  
- Provides a foundation for pipes, redirections, logical operators, and subshells

