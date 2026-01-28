# Signal and Job Control Plan for 0-shell

## 1. Purpose
This document defines **how signals and job control are handled** in 0-shell. It specifies process groups, terminal control, signal routing, and job state transitions.

Goal:
- Behave like a real Unix shell
- Remain predictable and debuggable
- Avoid signal races and zombies

---

## 2. Core Concepts

### 2.1 Jobs
A *job* is a group of one or more processes launched together.

Examples:
- A single command: `ls`
- A pipeline: `cat a | grep b`

Each job has:
- Job ID (jid)
- Process group ID (pgid)
- State
- Command string (for `jobs` output)

---

### 2.2 Job States

| State | Meaning |
|------|--------|
| Running | Executing in foreground or background |
| Stopped | Suspended by SIGTSTP / SIGSTOP |
| Done | All processes exited |

---

## 3. Process Groups (PGID)

### Rules
- Every job has **one process group**
- All processes in a pipeline share the same PGID
- The first child sets the PGID

### Why
- Terminal signals (Ctrl+C, Ctrl+Z) target process groups
- Enables foreground/background switching

---

## 4. Terminal Control

### Foreground Job
- Shell gives terminal control to job PGID
- Terminal sends signals to job

### Background Job
- Shell keeps terminal control
- Job does not receive terminal signals

### APIs Used
- `tcsetpgrp()`
- `tcgetpgrp()`

---

## 5. Signal Routing Rules

### Signals Received by Shell

| Signal | Behavior |
|------|---------|
| SIGINT | Forward to foreground job |
| SIGTSTP | Forward to foreground job |
| SIGCHLD | Reap children and update job states |
| SIGQUIT | Ignore |

Shell must **never exit** on SIGINT or SIGTSTP.

---

## 6. Child Process Signal Setup

Before `execve()` in child:
- Restore default signal handlers
- Unblock all signals

Shell-specific handlers must **not leak** into children.

---

## 7. SIGCHLD Handling

### Responsibilities
- Reap exited children
- Detect stopped/continued processes
- Update job table

### Rules
- Use non-blocking `waitpid(-1, WNOHANG | WUNTRACED | WCONTINUED)`
- Never block in signal handler
- Defer heavy logic to main loop

---

## 8. Job Table Design

Each job entry contains:
- jid
- pgid
- list of pids
- state
- exit status (if done)

Invariants:
- No zombie processes
- No stale job entries

---

## 9. Foreground / Background Transitions

### Launch Foreground Job
1. Fork processes
2. Set PGID
3. `tcsetpgrp()` to job
4. Wait until job exits or stops
5. Restore terminal to shell

### Launch Background Job
1. Fork processes
2. Set PGID
3. Do NOT wait
4. Print job info

---

## 10. Ctrl+C (SIGINT)

- Sent by terminal to foreground PGID
- Shell ignores it
- Foreground job terminates

Exit status:
- `128 + SIGINT`

---

## 11. Ctrl+Z (SIGTSTP)

- Sent by terminal to foreground PGID
- Job transitions to Stopped
- Shell regains terminal

---

## 12. Builtins and Job Control

Rules:
- Builtins executed in foreground **must not** break job control
- If builtin affects job state (`fg`, `bg`), it must manipulate PGID and terminal

---

## 13. Error Conditions

| Error | Behavior |
|-----|---------|
| Failed tcsetpgrp | Abort job safely |
| waitpid error | Log and continue |
| Unknown PID | Ignore |

---

## 14. Invariants

1. Shell always owns terminal when idle
2. Foreground job exclusively owns terminal
3. Background jobs never read terminal
4. SIGCHLD always reaps children

---

## 15. Summary
Signal and job control define **interactivity correctness**.

If this layer is correct:
- Pipelines behave
- Ctrl+C works
- Ctrl+Z works
- Shell feels real

If this layer is wrong:
- Zombies appear
- Shell freezes
- Terminal breaks

