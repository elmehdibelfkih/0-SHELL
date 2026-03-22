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

`ShellError` is the main error type for the shell. It is an enum that can represent all possible errors that can occur during the shell's operation.

**Variants:**
- `Io(#[from] std::io::Error)`: Wraps a standard I/O error. The `#[from]` attribute allows for automatic conversion from `std::io::Error` into a `ShellError`.
- `CommandNotFound(String)`: Represents an error where a command entered by the user could not be found.

### 3.2 `ParseError` (`src/error/parse_error.rs`)

`ParseError` is used for errors that occur during the parsing of user input.

**Variants:**
- `UnexpectedToken(String)`: Indicates that the parser encountered a token that it did not expect.

### 3.3 `ExecError` (`src/error/exec_error.rs`)

`ExecError` is used for errors that occur during the execution of a command.

**Variants:**
- `CommandNotFound(String)`: This is similar to the `ShellError` variant, but it is used specifically within the execution context. It can be converted into a `ShellError` when propagated up to the shell's core.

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
    PermissionDenied(String), // New error variant
}
```

Now, in the executor, you can return this new error:

```rust
// In src/exec/executor.rs (hypothetical)
use crate::error::ExecError;

pub fn execute_command(command: &str) -> Result<(), ExecError> {
    if !has_permission(command) {
        return Err(ExecError::PermissionDenied(command.to_string()));
    }
    // ...
    Ok(())
}
```

---

## 6. Final Note

This error handling strategy is designed to be extensible and robust. By following these conventions, we can ensure that 0-shell remains stable and provides clear feedback to the user when things go wrong.
