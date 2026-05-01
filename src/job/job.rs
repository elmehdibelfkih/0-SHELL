use crate::sys::process::Pid;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub enum JobState {
    Running,
    Stopped,
    Done(i32),
}

impl fmt::Display for JobState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JobState::Running => write!(f, "Running"),
            JobState::Stopped => write!(f, "Stopped"),
            JobState::Done(_) => write!(f, "Done"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Job {
    pub jid: usize,
    pub pgid: Pid,
    pub pids: Vec<Pid>,
    pub state: JobState,
    pub command: String,
}

impl Job {
    pub fn new(jid: usize, pgid: Pid, pids: Vec<Pid>, command: String) -> Self {
        Self { jid, pgid, pids, state: JobState::Running, command }
    }
}

pub struct JobManager {
    jobs: Vec<Job>,
    next_jid: usize,
    /// jid of the "current" job (most recently added/foregrounded)
    current: Option<usize>,
    /// jid of the "previous" job
    previous: Option<usize>,
}

impl JobManager {
    pub fn new() -> Self {
        Self { jobs: Vec::new(), next_jid: 1, current: None, previous: None }
    }

    pub fn add(&mut self, pgid: Pid, pids: Vec<Pid>, command: String) -> usize {
        let jid = self.next_jid;
        self.next_jid += 1;
        self.previous = self.current;
        self.current = Some(jid);
        self.jobs.push(Job::new(jid, pgid, pids, command));
        jid
    }

    pub fn get(&self, jid: usize) -> Option<&Job> {
        self.jobs.iter().find(|j| j.jid == jid)
    }

    pub fn get_mut(&mut self, jid: usize) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| j.jid == jid)
    }

    pub fn get_by_pid_mut(&mut self, pid: Pid) -> Option<&mut Job> {
        self.jobs.iter_mut().find(|j| j.pids.contains(&pid))
    }

    pub fn remove_done(&mut self) -> Vec<Job> {
        let mut done = Vec::new();
        self.jobs.retain(|j| {
            if matches!(j.state, JobState::Done(_)) {
                done.push(j.clone());
                false
            } else {
                true
            }
        });
        // update current/previous after removal
        if let Some(c) = self.current {
            if !self.jobs.iter().any(|j| j.jid == c) {
                self.current = self.jobs.last().map(|j| j.jid);
            }
        }
        done
    }

    pub fn iter(&self) -> impl Iterator<Item = &Job> {
        self.jobs.iter()
    }

    pub fn current_jid(&self) -> Option<usize> {
        self.current
    }

    pub fn previous_jid(&self) -> Option<usize> {
        self.previous
    }

    /// Returns the marker character for a job: '+' for current, '-' for previous, ' ' otherwise.
    pub fn marker(&self, jid: usize) -> char {
        if self.current == Some(jid) {
            '+'
        } else if self.previous == Some(jid) {
            '-'
        } else {
            ' '
        }
    }

    pub fn set_current(&mut self, jid: usize) {
        if self.current != Some(jid) {
            self.previous = self.current;
            self.current = Some(jid);
        }
    }
}
