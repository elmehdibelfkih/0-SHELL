# 0-SHELL

0-shell is a Unix-like shell implemented in Rust. It uses an Abstract Syntax Tree (AST) to parse and execute commands, and it supports a set of basic built-in commands.

## Learning resources (theoretical + practical)

### Parsing and AST

* Crafting Interpreters – Bob Nystrom (AST concepts)
* Engineering a Compiler – Cooper & Torczon
* POSIX Shell Command Language spec

### Shell internals

* bash source → parse.y
* toybox shell source (clean and small)
* busybox ash implementation

### Kernel relation

* man fork
* man execve
* man pipe
* man dup2

## Strategic advice (important)

### If you want this to succeed

* Do not start with pipes
* Implement built-ins first
* Write the AST before execution
* Delay job control
* Accept unsafe where required
* Test against POSIX behavior

### Do not

* Use async Rust
* Over-abstract early
* Chase perfect POSIX compliance initially
