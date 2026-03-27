# 0-shell Error Handling

## 1. Purpose

This document outlines the error handling strategy for **0-shell**. It defines the unified error types, their responsibilities, and the mechanisms for error propagation. The goal is to create a robust shell that gracefully handles failures without crashing.

Goals:
- Provide clear and consistent error messages.
- Distinguish between different kinds of errors (e.g., parsing vs. execution).
- Ensure that errors do not corrupt the shell's state.
- Make it easy to add new error types.

---

## 2. High-level system view

Error handling in 0-shell is built around a single, top-level error enum called `ShellError`. This enum wraps all other, more specific error types. This approach allows for a single, unified error type to be used throughout the shell's core logic, while still providing detailed information about the specific error that occurred.

The error handling system relies on the `thiserror` crate to reduce boilerplate and provide a clean, declarative way to define error types.

---

## 3. Error Types

### 3.1 `ShellError` (`src/error/shell_error.rs`)

`ShellError` is the top-level error type for the shell. All subsystem errors convert into it.

**Variants:**
- `Io(#[from] std::io::Error)`: Wraps a standard I/O error.
- `CommandNotFound(String)`: A command entered by the user could not be found.
- `Exec(#[from] ExecError)`: Wraps any execution error. The `#[from]` attribute allows automatic conversion from `ExecError` via `?`.

### 3.2 `ParseError` (`src/error/parse_error.rs`)

`ParseError` is used for errors that occur during the parsing of user input.

**Variants:**
- `UnexpectedToken(String)`: The parser encountered a token it did not expect.
- `InvalidRedirection`: Expected a word after a redirect operator.
- `UnclosedSubshell`: Missing closing `)`.
- `UnexpectedEof`: Input ended before the expression was complete.

### 3.3 `ExecError` (`src/error/exec_error.rs`)

`ExecError` covers all failures that occur during AST execution.

**Variants:**
- `CommandNotFound(String)`: The command could not be located in `PATH`. Exit code 127.
- `PermissionDenied(String)`: The command exists but is not executable. Exit code 126.
- `BadRedirection(String)`: A redirection target could not be opened.
- `Io(#[from] std::io::Error)`: Wraps I/O failures from syscalls (open, read, write, pipe).
- `ExitShell(i32)`: Raised by the `exit` builtin to signal the shell to terminate with the given code. This is not a real error — the shell core catches it to break the REPL loop cleanly.

---

## 4. Error Propagation

Errors are propagated using Rust's standard `Result` type and the `?` operator. Functions that can fail return a `Result<T, ShellError>`. When a function call that returns a `Result` is followed by `?`, the `?` operator will handle the error case. If the result is `Ok(value)`, it will unwrap the value. If the result is `Err(error)`, it will return the error from the current function.

This approach keeps the code clean and ensures that all errors are handled.

---

## 5. Adding a New Error

To add a new error type, follow these steps:

1.  **Define a new error variant:** Add a new variant to one of the existing error enums (`ParseError`, `ExecError`), or create a new error enum if the error belongs to a new category.
2.  **Add a `From` implementation (if necessary):** If you create a new error enum, you will need to add a `From` implementation to `ShellError` to allow for automatic conversion. The `thiserror` crate makes this easy with the `#[from]` attribute.
3.  **Use the new error:** In the code where the error can occur, return the new error variant wrapped in a `Result::Err`.

**Example:**

```rust
// In src/error/exec_error.rs
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ExecError {
    #[error("Command not found: {0}")]
    CommandNotFound(String),
    #[error("Permission denied: {0}")]
    PermissionDenied(String),
    #[error("Bad redirection: {0}")]
    BadRedirection(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("exit: {0}")]
    ExitShell(i32),
}
```

Usage in the executor:

```rust
use crate::error::ExecError;

pub fn open_redirect(path: &str) -> Result<(), ExecError> {
    std::fs::File::open(path)
        .map_err(|_| ExecError::BadRedirection(path.to_string()))?;
    Ok(())
}
```

---

## 6. Final Note

This error handling strategy is designed to be extensible and robust. By following these conventions, we can ensure that 0-shell remains stable and provides clear feedback to the user when things go wrong.
