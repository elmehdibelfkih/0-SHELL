# 0-shell

A Unix-like shell written in Rust, built around an AST-based parser and executor.

## Features

- AST-driven parsing and execution
- Pipelines (`|`), redirections (`>`, `<`, `>>`, `2>`)
- Logical operators (`&&`, `||`)
- Variable expansion (`$VAR`, `$?`)
- Command history and tab completion
- Signal handling (`Ctrl-C`, `Ctrl-Z`, `Ctrl-D`)
- Job control (foreground/background)
- Git branch display in prompt

## Built-in commands

| Command  | Description                        |
|----------|------------------------------------|
| `cd`     | Change directory                   |
| `pwd`    | Print working directory            |
| `echo`   | Print arguments                    |
| `export` | Set environment variables          |
| `unset`  | Unset environment variables        |
| `set`    | List all shell variables           |
| `ls`     | List directory contents            |
| `cat`    | Concatenate and print files        |
| `cp`     | Copy files                         |
| `mv`     | Move/rename files                  |
| `rm`     | Remove files                       |
| `mkdir`  | Create directories                 |
| `exit`   | Exit the shell                     |

## Architecture

```
src/
├── lexer/      Token stream from raw input
├── parser/     AST construction (grammar, precedence)
├── ast/        AST node definitions
├── exec/       Executor (pipeline, logical, redirection)
├── builtins/   Built-in command implementations
├── repl/       REPL loop, prompt, history, completion
├── job/        Job and process tracking
├── signal/     Signal handlers and masks
├── sys/        Low-level syscall wrappers (fork, pipe, dup2…)
├── io/         I/O abstractions
├── util/       Env, path, expansion helpers
└── error/      Error types
```

## Requirements

- Rust (stable, edition 2024) — install via [rustup](https://rustup.rs)

## Build & Install

```bash
# Build (debug)
make

# Build (release) and install to ~/.local/bin
make install

# Set zero_shell as your default login shell
make set-default-shell

# Run tests
make test

# Uninstall
make uninstall
```

The installer adds `~/.local/bin` to your `PATH` in `~/.bashrc` / `~/.zshrc` if not already present, and creates a default `~/.zeroshrc` config file.

## Usage

```bash
zero_shell          # start interactive session
zero_shell -c "ls"  # run a single command
```

### Pipelines

```bash
ls | cat
cat file.txt | grep hello | cat
```

### Redirections

```bash
echo hello > out.txt       # stdout to file (overwrite)
echo hello >> out.txt      # stdout to file (append)
cat < out.txt              # stdin from file
ls /bad 2> err.txt         # stderr to file
```

### Logical operators

```bash
make && echo "build ok"
make || echo "build failed"
```

### Variables

```bash
export NAME=world
echo $NAME          # world
echo $?             # exit code of last command
unset NAME
set                 # list all variables
```

### History

- `↑` / `↓` — navigate command history (prefix-aware)
- History is persisted to `$HISTFILE` (default `~/.zsh_history`)
- `HISTSIZE` controls the maximum number of entries (default 1000)

### Tab completion

- `Tab` on the first word completes command names from `$PATH`
- `Tab` on subsequent words completes file and directory paths

### Signals & job control

| Key        | Behaviour                        |
|------------|----------------------------------|
| `Ctrl-C`   | Interrupt current foreground job |
| `Ctrl-Z`   | Suspend current foreground job   |
| `Ctrl-D`   | Exit the shell (EOF)             |

### Prompt

The prompt shows the current directory and, when inside a git repository, the active branch and a `✗` indicator if there are uncommitted changes:

```
➜ my-project git:(main) ✗
```

The `➜` symbol turns red when the last command exited with a non-zero status.

## License

See [LICENSE](LICENSE).
