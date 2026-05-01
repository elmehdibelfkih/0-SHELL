# Job Control

Job control lets you suspend, resume, and manage multiple processes from a single shell session.

## Concepts

- **Job** — one or more processes launched together (a command or pipeline).
- **Process group (PGID)** — all processes in a job share one PGID; terminal signals target the whole group.
- **Foreground job** — owns the terminal; receives keyboard signals.
- **Background job** — runs without the terminal; started with `&`.

## Job States

| State   | Meaning                              |
|---------|--------------------------------------|
| Running | Executing (foreground or background) |
| Stopped | Suspended by `Ctrl+Z` / SIGTSTP      |
| Done    | All processes have exited            |

## Builtins

### `jobs [-l]`

List all active jobs.

```
$ sleep 50 &
[1] 8870
$ jobs
[1]+  Running                 sleep 50 &
$ jobs -l
[1]+ 8870 Running                 sleep 50 &
```

- `-l` — also show the process group ID (PGID).
- `+` marks the current (most recent) job; `-` marks the previous one.

### `fg [%jid]`

Bring a job to the foreground. Resumes it if stopped.

```
$ sleep 50 &
[1] 8870
$ fg %1
sleep 50
```

If no job ID is given, the current job (`+`) is used.

### `bg [%jid]`

Resume a stopped job in the background.

```
$ sleep 50
^Z
[1]+ Stopped    sleep 50
$ bg %1
[1]+ sleep 50 &
```

If no job ID is given, the current job is used.

### `kill [-SIGNAL] pid|%jid ...`

Send a signal to a process or job.

```
$ kill 8870          # send SIGTERM to PID 8870
$ kill %1            # send SIGTERM to job 1's process group
$ kill -9 %1         # send SIGKILL
$ kill -KILL %1      # same, by name
```

Default signal is `SIGTERM` (15).

## Keyboard Shortcuts

| Key      | Effect                                      |
|----------|---------------------------------------------|
| `Ctrl+C` | Send SIGINT to the foreground job           |
| `Ctrl+Z` | Send SIGTSTP to the foreground job (stops it) |
| `Ctrl+D` | EOF — exit the shell if input buffer is empty |

## Background Execution

Append `&` to run a command or pipeline in the background:

```
$ ls -lRr / 2>1 >/dev/null &
[1] 8287
$ sleep 50 &
[2] 8870
$ jobs
[1]-  Running    ls -lRr / 2>1 >/dev/null &
[2]+  Running    sleep 50 &
```

The shell prints `[jid] pgid` when a background job starts, and a completion notice when it finishes.

## Implementation Notes

- Each job's first child PID becomes the PGID for the whole job.
- The shell calls `setpgid()` in both parent and child (race-free double-set).
- `tcsetpgrp()` transfers terminal ownership between shell and foreground job.
- The shell ignores `SIGINT`, `SIGQUIT`, `SIGTSTP`, `SIGTTIN`, `SIGTTOU`; children restore defaults before `execve`.
- Background job completion is detected via non-blocking `waitpid(-1, WNOHANG)` before each prompt.
