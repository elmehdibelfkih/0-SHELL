use libc::{sigaction, sigemptyset, SA_RESTART, SIGINT, SIGQUIT, SIGTSTP, SIGTTIN, SIGTTOU, SIG_IGN};
use std::io;
use std::mem;
use std::ptr;

pub struct SignalManager;

impl SignalManager {
    /// Configures the shell to ignore job control and interrupt signals.
    pub fn setup_shell_signals() -> io::Result<()> {
        unsafe {
            // Ignore Ctrl+C (Interrupt)
            Self::ignore_signal(SIGINT)?;
            // Ignore Ctrl+\ (Quit)
            Self::ignore_signal(SIGQUIT)?;
            // Ignore Ctrl+Z (Suspend)
            Self::ignore_signal(SIGTSTP)?;
            // Ignore background read/write attempts
            Self::ignore_signal(SIGTTIN)?;
            Self::ignore_signal(SIGTTOU)?;
        }
        Ok(())
    }

    unsafe fn ignore_signal(signum: libc::c_int) -> io::Result<()> {
        let mut sa: sigaction = mem::zeroed();
        
        // Set the action to Ignore
        sa.sa_sigaction = SIG_IGN;
        
        // Initialize an empty signal mask
        sigemptyset(&mut sa.sa_mask);
        
        // Restart interruptible system calls (like read) if interrupted
        sa.sa_flags = SA_RESTART;

        if sigaction(signum, &sa, ptr::null_mut()) == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}