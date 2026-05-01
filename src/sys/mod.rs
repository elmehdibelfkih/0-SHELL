pub mod fd;
pub mod pipe;
pub mod process;
pub mod signal;
pub mod terminal;
pub mod wait;

pub use fd::{close, dup, dup2};
pub use pipe::pipe;
pub use process::{Pid, execve, fork};
pub use signal::{getpid, ignore_signal, kill, restore_default_signal, setpgid, tcsetpgrp};
pub use terminal::Terminal;
pub use wait::{WaitStatus, waitpid, waitpid_nohang, waitpid_status};
