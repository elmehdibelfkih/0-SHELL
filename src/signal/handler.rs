use crate::sys::signal;
use libc::{SIGINT, SIGQUIT, SIGTSTP, SIGTTIN, SIGTTOU};
use std::io;

pub struct SignalManager;

impl SignalManager {
    /// Configures the shell to ignore job control and interrupt signals.
    pub fn setup_shell_signals() -> io::Result<()> {
        // Ignore Ctrl+C (Interrupt)
        signal::ignore_signal(SIGINT)?;
        // Ignore Ctrl+\ (Quit)
        signal::ignore_signal(SIGQUIT)?;
        // Ignore Ctrl+Z (Suspend)
        signal::ignore_signal(SIGTSTP)?;
        // Ignore background read/write attempts
        signal::ignore_signal(SIGTTIN)?;
        signal::ignore_signal(SIGTTOU)?;
        Ok(())
    }
}