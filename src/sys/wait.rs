use crate::sys::process::Pid;
use std::io;

pub fn waitpid(pid: Pid) -> io::Result<i32> {
    let mut status = 0i32;
    let ret = unsafe { libc::waitpid(pid, &mut status, 0) };
    if ret == -1 {
        return Err(io::Error::last_os_error());
    }
    let code = if libc::WIFEXITED(status) {
        libc::WEXITSTATUS(status)
    } else if libc::WIFSIGNALED(status) {
        128 + libc::WTERMSIG(status)
    } else {
        0
    };
    Ok(code)
}
