use libc::{SA_RESTART, SIG_IGN, sigaction, sigemptyset};
use std::io;
use std::mem;
use std::ptr;

pub fn ignore_signal(signum: libc::c_int) -> io::Result<()> {
    unsafe {
        let mut sa: sigaction = mem::zeroed();
        sa.sa_sigaction = SIG_IGN;
        sigemptyset(&mut sa.sa_mask);
        sa.sa_flags = SA_RESTART;
        if sigaction(signum, &sa, ptr::null_mut()) == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}
