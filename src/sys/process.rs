// use std::ptr::null;

// This module would contain functions, not structs, that wrap unsafe syscalls.
// /`/ src/sys/process.rs`
pub type Pid = libc::pid_t;

pub fn fork() -> Result<Pid, std::io::Error> {
    let pid = unsafe { libc::fork() };
    if pid == -1 {
        return Err(std::io::Error::last_os_error());
    } else {
        Ok(pid)
    }
    
}

pub fn execve(path: &str, args: &[&str], env: &[&str]) -> Result<(), std::io::Error> {
    unsafe {
        let c_path = std::ffi::CString::new(path)?;
        let c_args: Vec<std::ffi::CString> = args
            .iter()
            .map(|&s| std::ffi::CString::new(s))
            .collect::<Result<_, _>>()?;
        let c_env: Vec<std::ffi::CString> = env
            .iter()
            .map(|&s| std::ffi::CString::new(s))
            .collect::<Result<_, _>>()?;

        let mut ptr_args: Vec<*const libc::c_char> = c_args.iter().map(|s| s.as_ptr()).collect();
        ptr_args.push(std::ptr::null());

        let mut ptr_env: Vec<*const libc::c_char> = c_env.iter().map(|s| s.as_ptr()).collect();
        ptr_env.push(std::ptr::null());

        if libc::execve(c_path.as_ptr(), ptr_args.as_ptr(), ptr_env.as_ptr()) == -1 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}
