# Execution Semantics for 0-shell

## 1. Purpose
This document defines **how AST nodes are executed** and how execution state (exit codes, file descriptors, processes, and signals) flows through the shell.

Execution semantics answer one question:
> Given a valid AST, *what exactly happens at runtime?*

This is the contract between **parser/AST** and **executor**.

---

## 2. Global Execution Model

### 2.1 Single Entry Point
- The executor receives a root `Node`
- Execution always starts at the root
- Each node returns an **exit status** (`i32`)

```
execute(node) -> exit_code
```

### 2.2 Execution Context
Every execution runs with a context containing:
- Current working directory
- Environment variables
- Process group ID
- Signal mask
- File descriptor table (stdin, stdout, stderr)

Context is **copied or modified** depending on node type.

---

## 3. Exit Status Rules

- Exit status follows POSIX conventions
- `0`   → success
- `!=0` → failure

Propagation rules:
- Commands return their process exit code
- Pipelines return the **last command's** exit code
- Logical nodes depend on operator semantics
- Sequences return the last executed node’s status

---

## 4. Node-by-Node Semantics

## 4.1 Command Node

### Behavior
- Resolve command name
- Apply redirections
- Execute built-in **or** external command

### Steps
1. Prepare redirections
2. If builtin:
   - Execute in current process
3. Else:
   - `fork()`
   - Child: `execve()`
   - Parent: `waitpid()`

### Exit Code
- Builtin returns directly
- External command returns child exit status

---

## 4.2 Redirection Semantics

Redirections are applied **before execution**.

| Operator | Effect |
|--------|-------|
| `<` | Replace stdin |
| `>` | Replace stdout (truncate) |
| `>>` | Replace stdout (append) |
| `<<` | Here-doc input |

Rules:
- Redirections are applied left-to-right
- Last redirection on same fd wins
- Failure aborts command execution

---

## 4.3 Pipeline Node

### Behavior
- Commands connected via pipes
- Each command runs in its own process

### Steps
1. Create N−1 pipes
2. For each command:
   - Fork process
   - Connect stdin/stdout to pipes
   - Execute command
3. Parent waits for all children

### Exit Code
- Exit status of **last command**

### Signals
- All pipeline processes share a process group

---

## 4.4 Logical Node (`&&`, `||`)

| Operator | Rule |
|--------|------|
| `A && B` | Execute B only if A returns 0 |
| `A || B` | Execute B only if A returns non-zero |

### Exit Code
- Exit code of last executed branch

---

## 4.5 Sequence Node (`;`)

### Behavior
- Execute nodes sequentially
- No dependency on exit code

### Exit Code
- Exit status of last node

---

## 4.6 Subshell Node

### Behavior
- Execute body in a **new process**
- Environment and directory changes are isolated

### Steps
1. `fork()`
2. Child executes body AST
3. Parent waits

### Exit Code
- Exit code of subshell process

---

## 4.7 Background Execution (`&`)

### Behavior
- Command or pipeline executes asynchronously

### Rules
- Shell does not wait
- Exit status is not propagated
- Job is registered in job table

---

## 5. Signal Semantics

### Ctrl+C (SIGINT)
- Foreground job receives SIGINT
- Shell itself does not exit

### Ctrl+Z (SIGTSTP)
- Foreground job stops
- Job moved to background list

### SIGCHLD
- Shell reaps children
- Updates job table

---

## 6. Error Handling Rules

- Redirection failure aborts execution
- Exec failure prints error and returns 127
- Signal termination returns `128 + signal`

---

## 7. Execution Invariants

1. AST is never modified during execution
2. Executor never inspects tokens
3. Exit status always flows upward
4. Shell never crashes on child failure

---

## 8. Execution Order Summary

```
input
  ↓
lexer → parser → AST
  ↓
executor.walk(AST)
  ↓
process creation / syscalls
  ↓
exit code propagation
```

---

## 9. Summary
Execution semantics define:
- *What runs*
- *When it runs*
- *How failures propagate*
- *How Unix rules are respected*

This document is the **runtime contract** of 0-shell.

