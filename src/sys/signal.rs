use libc::{SA_RESTART, SIG_DFL, SIG_IGN, sigaction, sigemptyset};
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

pub fn restore_default_signal(signum: libc::c_int) -> io::Result<()> {
    unsafe {
        let mut sa: sigaction = mem::zeroed();
        sa.sa_sigaction = SIG_DFL;
        sigemptyset(&mut sa.sa_mask);
        sa.sa_flags = 0;
        if sigaction(signum, &sa, ptr::null_mut()) == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

pub fn kill(pid: libc::pid_t, sig: libc::c_int) -> io::Result<()> {
    if unsafe { libc::kill(pid, sig) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn setpgid(pid: libc::pid_t, pgid: libc::pid_t) -> io::Result<()> {
    if unsafe { libc::setpgid(pid, pgid) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn tcsetpgrp(fd: libc::c_int, pgid: libc::pid_t) -> io::Result<()> {
    if unsafe { libc::tcsetpgrp(fd, pgid) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

pub fn getpid() -> libc::pid_t {
    unsafe { libc::getpid() }
}
