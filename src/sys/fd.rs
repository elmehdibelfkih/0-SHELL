use std::io;

pub fn dup(fd: i32) -> io::Result<i32> {
    let new_fd = unsafe { libc::dup(fd) };
    if new_fd == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(new_fd)
}

pub fn dup2(old_fd: i32, new_fd: i32) -> io::Result<()> {
    if unsafe { libc::dup2(old_fd, new_fd) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}


pub fn close(fd: i32) -> io::Result<()> {
    if unsafe { libc::close(fd) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}
