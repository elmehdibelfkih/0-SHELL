use crate::sys::process::Pid;
use std::io;

pub enum WaitStatus {
    Exited(i32),
    Signaled(i32),
    Stopped(i32),
    Continued,
}

fn decode_status(status: i32) -> WaitStatus {
    if libc::WIFEXITED(status) {
        WaitStatus::Exited(libc::WEXITSTATUS(status))
    } else if libc::WIFSIGNALED(status) {
        WaitStatus::Signaled(128 + libc::WTERMSIG(status))
    } else if libc::WIFSTOPPED(status) {
        WaitStatus::Stopped(libc::WSTOPSIG(status))
    } else {
        WaitStatus::Continued
    }
}

/// Blocking wait; returns exit code (or 128+sig).
pub fn waitpid(pid: Pid) -> io::Result<i32> {
    let mut status = 0i32;
    loop {
        let ret = unsafe { libc::waitpid(pid, &mut status, libc::WUNTRACED) };
        if ret == -1 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(e);
        }
        break;
    }
    Ok(match decode_status(status) {
        WaitStatus::Exited(c) | WaitStatus::Signaled(c) => c,
        WaitStatus::Stopped(_) => -1, // caller checks via wait_status_raw
        WaitStatus::Continued => 0,
    })
}

/// Blocking wait that also returns whether the process was stopped.
pub fn waitpid_status(pid: Pid) -> io::Result<WaitStatus> {
    let mut status = 0i32;
    loop {
        let ret = unsafe { libc::waitpid(pid, &mut status, libc::WUNTRACED) };
        if ret == -1 {
            let e = io::Error::last_os_error();
            if e.raw_os_error() == Some(libc::EINTR) {
                continue;
            }
            return Err(e);
        }
        break;
    }
    Ok(decode_status(status))
}

/// Non-blocking reap of any child; returns (pid, WaitStatus) or None if no child changed.
pub fn waitpid_nohang() -> io::Result<Option<(Pid, WaitStatus)>> {
    let mut status = 0i32;
    let ret = unsafe {
        libc::waitpid(-1, &mut status, libc::WNOHANG | libc::WUNTRACED | libc::WCONTINUED)
    };
    if ret == -1 {
        let e = io::Error::last_os_error();
        if e.raw_os_error() == Some(libc::ECHILD) {
            return Ok(None);
        }
        return Err(e);
    }
    if ret == 0 {
        return Ok(None);
    }
    Ok(Some((ret, decode_status(status))))
}
