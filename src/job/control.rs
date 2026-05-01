use crate::job::job::JobManager;
use crate::sys::process::Pid;

pub struct JobControl {
    pub manager: JobManager,
    pub shell_pgid: Pid,
}

impl JobControl {
    pub fn new() -> Self {
        let shell_pgid = unsafe { libc::getpgrp() };
        Self { manager: JobManager::new(), shell_pgid }
    }
}
