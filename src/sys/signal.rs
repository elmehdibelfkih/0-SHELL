use libc::{sigaction, sigemptyset, SA_RESTART, SIG_IGN};
use std::io;
use std::mem;
use std::ptr;

/// This function is a safe wrapper around the unsafe `sigaction` syscall.
/// It is used to ignore a given signal.
///
/// # Safety
///
/// The `sigaction` syscall is unsafe because it can have process-wide effects
/// and interact with other parts of the program in unexpected ways.
///
/// This function is safe because:
/// 1. It is only used to set the signal handler to `SIG_IGN` (Ignore). This is a safe and well-defined action.
/// 2. It initializes the `sigaction` struct to zero using `mem::zeroed()`, which is a safe way to initialize this struct.
/// 3. It initializes the signal mask to an empty set using `sigemptyset`, which prevents any signals from being blocked during the handler's execution (which is irrelevant for `SIG_IGN`).
/// 4. It uses `SA_RESTART` to ensure that system calls are automatically restarted if interrupted by this signal, which is a safe default.
/// 5. The `sigaction` call itself is wrapped in an unsafe block and its return value is checked for errors.
///
/// The invariant we rely on is that setting a signal to be ignored is a safe, atomic operation that does not corrupt memory or cause undefined behavior.
pub fn ignore_signal(signum: libc::c_int) -> io::Result<()> {
    unsafe {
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
