# 0-shell Architecture

## 1. Purpose

This document defines the internal architecture of **0-shell**, a minimalist but real Unix-like shell written in Rust. It specifies subsystem responsibilities, control flow, dependency rules, and safety boundaries. This document is a **design contract**: implementation must follow it.

Goals:
- Correct Unix semantics
- Clear separation of concerns
- Contained `unsafe` usage
- Incremental extensibility (pipes, redirections, job control)

Non-goals:
- Full POSIX compliance
- Feature parity with bash/zsh
- Performance micro-optimizations

---

## 2. High-level system view

0-shell is a **language interpreter + process orchestrator**. It converts user input into an Abstract Syntax Tree (AST) and executes that tree by interacting with the kernel.

High-level pipeline:

```
User Input
   ↓
REPL (prompt + reader)
   ↓
Lexer (tokens)
   ↓
Parser (grammar → AST)
   ↓
Executor (AST walk)
   ↓
System Layer (syscalls)
   ↓
Kernel
```

Each stage is isolated and testable.

---

## 3. Subsystem overview

### 3.1 REPL (`src/repl/`)

**Responsibility**:
- Display prompt
- Read user input
- Handle EOF (Ctrl+D)
- Forward complete lines to the shell core

**Must NOT**:
- Parse input
- Execute commands
- Call syscalls directly

---

### 3.2 Shell Core (`src/shell.rs`)

**Responsibility**:
- Orchestrate one command cycle
- Hold shell-global state:
  - environment
  - current working directory
  - last exit status
- Connect lexer → parser → executor

The shell core is the **control plane** of the program.

---

### 3.3 Lexer (`src/lexer/`)

**Responsibility**:
- Convert raw input string into tokens
- Handle:
  - whitespace
  - quoting
  - escaping
  - operators (`|`, `&&`, `||`, `>`, `<`, `;`)

**Output**: token stream

**Must NOT**:
- Enforce grammar
- Build AST
- Execute anything

---

### 3.4 Parser (`src/parser/`)

**Responsibility**:
- Consume tokens
- Enforce grammar rules
- Build AST
- Detect syntax errors

**Output**: AST root node

**Must NOT**:
- Execute commands
- Perform syscalls

The parser defines the shell language.

---

### 3.5 AST (`src/ast/`)

**Responsibility**:
- Represent command structure
- Encode precedence and grouping
- Be pure data (no logic, no syscalls)

AST nodes represent *meaning*, not *execution*.

---

### 3.6 Executor (`src/exec/`)

**Responsibility**:
- Walk the AST
- Decide execution strategy per node
- Invoke built-ins or system processes
- Propagate exit status

Execution is deterministic and driven entirely by the AST.

---

### 3.7 Built-ins (`src/builtins/`)

**Responsibility**:
- Implement internal commands (`cd`, `ls`, `echo`, etc.)
- Operate in the shell process when required

**Important**:
- Built-ins must respect redirections
- Some built-ins must NOT fork (`cd`, `exit`)

---

### 3.8 System Interface (`src/sys/`)

**Responsibility**:
- Provide safe wrappers over syscalls
- Contain all `unsafe` code
- Handle:
  - processes
  - pipes
  - file descriptors
  - terminal control

This is the **only layer allowed to touch the kernel directly**.

---

### 3.9 Signals (`src/signal/`)

**Responsibility**:
- Centralized signal handling
- Signal masking
- SIGINT / SIGCHLD coordination

Signal handlers must be minimal and delegate logic to safe code.

---

### 3.10 Job Control (`src/job/`)

**Responsibility**:
- Track jobs and process groups
- Foreground/background control
- Terminal ownership

This subsystem depends on `signal/` and `sys/`.

---

### 3.11 IO (`src/io/`)

**Responsibility**:
- File abstraction
- Buffered input/output
- Shared IO utilities for built-ins and executor

---

### 3.12 Errors (`src/error/`)

**Responsibility**:
- Unified error types
- Separate parse errors from execution errors
- Define fatal vs recoverable errors

---

## 4. Dependency rules (CRITICAL)

Allowed dependency direction:

```
repl → shell
shell → lexer → parser → ast
shell → exec → sys
exec → builtins
exec → signal
job → signal → sys
```

**Forbidden**:
- lexer depending on parser
- parser depending on exec
- ast depending on anything
- sys depending on higher layers

Breaking these rules introduces architectural debt.

---

## 5. Safety and `unsafe` policy

Rules:
- `unsafe` is allowed ONLY in `src/sys/`
- `unsafe` blocks must be minimal
- Each `unsafe` block must have a comment explaining:
  - why it is safe
  - what invariant is relied upon

No other module may use `unsafe`.

---

## 6. Command lifecycle (single iteration)

1. Prompt displayed
2. User input read
3. Input tokenized
4. Tokens parsed into AST
5. AST executed
6. Exit status captured
7. Shell state updated
8. Prompt displayed again

Failure at any stage must not crash the shell.

---

## 7. Testing philosophy

- Lexer, parser, and AST must be unit-testable
- Execution tested via integration tests
- System calls mocked where possible

---

## 8. Architectural invariants

These must always hold:

- Parsing and execution are separate
- AST contains no behavior
- syscalls are centralized
- Shell remains responsive to signals
- Errors do not corrupt global state

---

## 9. Evolution plan

Initial version:
- No job control
- Foreground execution only

Future versions:
- Background jobs
- `fg` / `bg`
- Advanced redirections

Architecture must not change to support these.

---

## 10. Final note

This architecture prioritizes **correctness and maintainability** over feature count. Any deviation must be justified and documented.

