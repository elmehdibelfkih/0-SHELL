# Environment Improvements — Work Plan

This document tracks all planned work for improving the shell environment in 0-shell.
Each task is self-contained and ordered by dependency. Complete them top-to-bottom.

---

## Context

The current `Env` struct (`src/util/env.rs`) holds a single flat `HashMap<String, String>` that
merges both **process environment variables** (exported, inherited by children) and any
shell-internal state. There is no distinction between:

- Variables that should be exported to child processes (`export VAR=val`)
- Variables that are local to the shell session only (`local_vars`)
- Read-only / special variables (`$?`, `$$`, `$0`)

The executor (`src/exec/executor.rs`) already passes the full `vars` map to `execve`, which means
every variable — including shell-internal ones — leaks into child processes. This must be fixed.

---

## Task 1 — Split `Env` into exported vs. local variables

**File:** `src/util/env.rs`

**What to do:**

Add a second `HashMap` inside `Env` to hold shell-local variables that must **not** be passed to
child processes via `execve`.

```rust
pub struct Env {
    exported: HashMap<String, String>,  // visible to child processes
    local:    HashMap<String, String>,  // shell-session only, never exported
    exit_code: i32,
}
```

**Rules:**
- `Env::new()` populates `exported` from `std::env::vars()` (same as today).
- `local` starts empty.
- `get(key)` checks `local` first, then `exported` (local shadows exported).
- `set(key, value)` writes to `local` by default.
- A new `export(key)` method moves a key from `local` → `exported` (or sets it directly in
  `exported` if it does not exist in `local`).
- `get_exported()` replaces `get_vars()` and returns only `&exported` — used by `exec_in_child`.

**Why:** Prevents shell-internal variables from polluting child process environments, matching
POSIX behavior where only explicitly exported variables are inherited.

---

## Task 2 — Support variable assignment syntax (`NAME=value`)

**Files:** `src/lexer/lexer.rs`, `src/lexer/token.rs`, `src/parser/grammar.rs`,
`src/ast/node.rs`, `src/exec/executor.rs`

**What to do:**

Detect the pattern `WORD` where the literal contains `=` with a valid identifier on the left side,
and treat it as an assignment rather than a command name.

### Step 2a — Lexer: emit `Token::Assign`

In `src/lexer/token.rs`, add:

```rust
Token::Assign { name: String, value: Vec<WordPart> },
```

In `src/lexer/lexer.rs`, after reading a word, check whether the resulting `Literal` part matches
`^[A-Za-z_][A-Za-z0-9_]*=`. If yes, split at the first `=` and emit `Token::Assign`.

### Step 2b — AST: add `Node::Assign`

In `src/ast/node.rs`, add:

```rust
pub struct Assign {
    pub name:  String,
    pub value: Vec<WordPart>,
}
```

And add `Node::Assign(Assign)` to the `Node` enum.

### Step 2c — Parser: handle `Token::Assign` in `nud`

In `src/parser/grammar.rs`, inside `nud`, add a match arm for `Token::Assign`:

```rust
Token::Assign { name, value } => Ok(Node::Assign(Assign { name, value })),
```

POSIX also allows assignments as prefixes to a command (`A=1 cmd`). Defer that for a later task.

### Step 2d — Executor: execute `Node::Assign`

In `src/exec/executor.rs`, add a match arm:

```rust
Node::Assign(a) => {
    let value = expand_word(&a.value, env);
    env.set(&a.name, value);
    Ok(0)
}
```

**Why:** `NAME=value` is the most fundamental shell feature. Without it, users cannot set
variables interactively. This is a prerequisite for the `export` and `set` builtins.

---

## Task 3 — Add `export` builtin

**Files:** `src/builtins/export.rs` (new), `src/builtins/mod.rs`

**What to do:**

Create `src/builtins/export.rs`:

```rust
// export [NAME[=VALUE] ...]
// With no args: print all exported variables as "export NAME=VALUE"
// With NAME: move NAME from local to exported
// With NAME=VALUE: set and export in one step
pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> { ... }
```

Register it in `src/builtins/mod.rs` alongside the existing builtins.

**Behavior:**
- `export` (no args) → print each exported variable as `export NAME=VALUE`, sorted.
- `export NAME` → mark `NAME` as exported (move from local to exported).
- `export NAME=VALUE` → set `NAME` to `VALUE` and mark it exported.

**Why:** Required to pass variables to child processes. Matches POSIX `export` semantics exactly.

---

## Task 4 — Add `set` builtin

**Files:** `src/builtins/set.rs` (new), `src/builtins/mod.rs`

**What to do:**

Create `src/builtins/set.rs`:

```rust
// set (no args): print all variables (local + exported) as "NAME=VALUE", sorted
// set NAME VALUE: set a local variable (same as NAME=VALUE assignment)
pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> { ... }
```

Register it in `src/builtins/mod.rs`.

**Behavior:**
- `set` (no args) → print all variables (local + exported merged, local wins on conflict), sorted.
- `set NAME VALUE` → equivalent to `env.set(NAME, VALUE)` (writes to local).

**Note:** Full POSIX `set` with option flags (`-e`, `-x`, etc.) is out of scope. Only the
variable-listing and variable-setting forms are needed now.

**Why:** `set` is the standard way to inspect the full shell environment and to set local
variables programmatically.

---

## Task 5 — Add `unset` builtin

**Files:** `src/builtins/unset.rs` (new), `src/builtins/mod.rs`

**What to do:**

Create `src/builtins/unset.rs`:

```rust
// unset NAME [...]: remove NAME from both local and exported maps
pub fn run(args: &[String], env: &mut Env) -> Result<i32, ExecError> { ... }
```

Add `remove(key)` method to `Env` that deletes from both maps.

**Behavior:**
- `unset NAME` → removes `NAME` from local and exported.
- `unset NAME1 NAME2 ...` → removes each name.
- Returns 0 always (POSIX: unset of non-existent variable is not an error).

**Why:** Completes the variable lifecycle: create → export → unset.

---

## Task 6 — Expose `$?` as a readable variable

**File:** `src/util/expand.rs`

**What to do:**

In `expand_word` / `expand_vars`, before looking up a variable name in `env.get()`, handle the
special names:

| Name | Expands to |
|------|-----------|
| `?`  | `env.get_exit_code().to_string()` |
| `$`  | current process PID (`std::process::id()`) |
| `0`  | shell name (hardcode `"0-shell"` for now) |

These are read-only pseudo-variables; they must never be settable via `NAME=value`.

**Why:** `$?` is used constantly in shell scripts and interactive use (`echo $?`). It is already
tracked in `Env::exit_code` — this task just wires it to the expander.

---

## Task 7 — Assignment prefix before a command (`A=1 cmd`)

**Files:** `src/ast/node.rs`, `src/parser/grammar.rs`, `src/exec/executor.rs`

**What to do:**

POSIX allows one or more `NAME=VALUE` tokens before a command name. These assignments are
**temporary**: they apply only for the duration of that command and do not persist in the shell
environment.

### Step 7a — Extend `Command` node

```rust
pub struct Command {
    pub assigns:   Vec<Assign>,          // ← new: prefix assignments
    pub name:      Vec<WordPart>,
    pub args:      Vec<Vec<WordPart>>,
    pub redirects: Vec<Redirection>,
}
```

### Step 7b — Parser: collect leading `Token::Assign` tokens in `nud`

Before reading the command name, loop consuming `Token::Assign` tokens and push them into
`assigns`. Stop when the next token is not an assign.

### Step 7c — Executor: apply prefix assignments temporarily

For builtins: set each assign in `env`, run the builtin, then restore the old values.
For external commands: pass the assigns as extra `KEY=VALUE` entries prepended to the `envp`
array in `exec_in_child`, without touching the shell's own `Env`.

**Why:** This is standard POSIX behavior (`PATH=/tmp cmd`, `LC_ALL=C sort file`).

---

## Dependency Order

```
Task 1  (split Env)
  └── Task 2  (assignment syntax)
        ├── Task 3  (export builtin)
        ├── Task 4  (set builtin)
        ├── Task 5  (unset builtin)
        └── Task 6  ($? expansion)   ← can be done in parallel with 3-5
              └── Task 7  (prefix assignments)
```

Start with Task 1. Every subsequent task depends on the new `Env` shape.

---

## Files touched summary

| File | Tasks |
|------|-------|
| `src/util/env.rs` | 1, 5 |
| `src/util/expand.rs` | 6 |
| `src/lexer/token.rs` | 2a |
| `src/lexer/lexer.rs` | 2a |
| `src/ast/node.rs` | 2b, 7a |
| `src/parser/grammar.rs` | 2c, 7b |
| `src/exec/executor.rs` | 2d, 7c |
| `src/builtins/export.rs` | 3 (new) |
| `src/builtins/set.rs` | 4 (new) |
| `src/builtins/unset.rs` | 5 (new) |
| `src/builtins/mod.rs` | 3, 4, 5 |
