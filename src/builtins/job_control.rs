use crate::error::ExecError;
use crate::job::{JobManager, JobState};
use crate::sys;
use crate::sys::WaitStatus;
use libc::{SIGCONT, SIGTERM, STDIN_FILENO};

/// `jobs [-l]`
pub fn builtin_jobs(args: &[String], manager: &JobManager, shell_pgid: libc::pid_t) -> i32 {
    let show_pids = args.iter().any(|a| a == "-l");
    let jobs: Vec<_> = manager.iter().collect();
    for job in &jobs {
        let marker = manager.marker(job.jid);
        if show_pids {
            println!(
                "[{}]{} {} {:<23} {}",
                job.jid, marker, job.pgid, job.state, job.command
            );
        } else {
            println!("[{}]{}  {:<23} {}", job.jid, marker, job.state, job.command);
        }
    }
    let _ = shell_pgid; // suppress unused warning
    0
}

/// `fg [%jid]`
pub fn builtin_fg(
    args: &[String],
    manager: &mut JobManager,
    shell_pgid: libc::pid_t,
) -> Result<i32, ExecError> {
    let jid = resolve_jid(args, manager, "fg")?;
    let (pgid, command) = {
        let job = manager
            .get_mut(jid)
            .ok_or_else(|| ExecError::CommandNotFound(format!("fg: %{}: no such job", jid)))?;
        job.state = JobState::Running;
        manager.set_current(jid);
        let j = manager.get(jid).unwrap();
        (j.pgid, j.command.clone())
    };

    println!("{}", command);

    // Give terminal to job
    sys::tcsetpgrp(STDIN_FILENO, pgid).ok();
    // Resume if stopped
    sys::kill(-pgid, SIGCONT).ok();

    // Wait for job to finish or stop
    let exit_code = wait_for_job(jid, manager)?;

    // Restore terminal to shell
    sys::tcsetpgrp(STDIN_FILENO, shell_pgid).ok();

    Ok(exit_code)
}

/// `bg [%jid]`
pub fn builtin_bg(args: &[String], manager: &mut JobManager) -> Result<i32, ExecError> {
    let jid = resolve_jid(args, manager, "bg")?;
    let (pgid, command) = {
        let job = manager
            .get_mut(jid)
            .ok_or_else(|| ExecError::CommandNotFound(format!("bg: %{}: no such job", jid)))?;
        if !matches!(job.state, JobState::Stopped) {
            eprintln!("bg: job {} already in background", jid);
            return Ok(1);
        }
        job.state = JobState::Running;
        let j = manager.get(jid).unwrap();
        (j.pgid, j.command.clone())
    };

    println!("[{}]+ {} &", jid, command);
    sys::kill(-pgid, SIGCONT).map_err(ExecError::Io)?;
    Ok(0)
}

/// `kill [-SIGNAL] pid|%jid ...`
pub fn builtin_kill(args: &[String], manager: &JobManager) -> i32 {
    if args.is_empty() {
        eprintln!("kill: usage: kill [-s sigspec | -n signum | -sigspec] pid | jobspec ...");
        return 1;
    }

    let (sig, targets) = parse_kill_args(args);

    let mut rc = 0;
    for target in targets {
        let pid = if let Some(jid_str) = target.strip_prefix('%') {
            match jid_str.parse::<usize>().ok().and_then(|j| manager.get(j)) {
                Some(job) => -job.pgid, // send to whole process group
                None => {
                    eprintln!("kill: %{}: no such job", jid_str);
                    rc = 1;
                    continue;
                }
            }
        } else {
            match target.parse::<libc::pid_t>() {
                Ok(p) => p,
                Err(_) => {
                    eprintln!("kill: {}: invalid argument", target);
                    rc = 1;
                    continue;
                }
            }
        };

        if sys::kill(pid, sig).is_err() {
            eprintln!("kill: ({}): {}", pid, std::io::Error::last_os_error());
            rc = 1;
        }
    }
    rc
}

// ── helpers ───────────────────────────────────────────────────────────────────

fn resolve_jid(
    args: &[String],
    manager: &JobManager,
    cmd: &str,
) -> Result<usize, ExecError> {
    if let Some(arg) = args.first() {
        parse_jid(arg)
            .ok_or_else(|| ExecError::CommandNotFound(format!("{}: {}: invalid job id", cmd, arg)))
    } else {
        manager
            .current_jid()
            .ok_or_else(|| ExecError::CommandNotFound(format!("{}: current: no such job", cmd)))
    }
}

fn parse_jid(s: &str) -> Option<usize> {
    s.strip_prefix('%').unwrap_or(s).parse::<usize>().ok()
}

fn parse_kill_args(args: &[String]) -> (libc::c_int, Vec<&str>) {
    let mut sig = SIGTERM;
    let mut start = 0;

    if let Some(first) = args.first() {
        if let Some(num_str) = first.strip_prefix("-") {
            if let Ok(n) = num_str.parse::<libc::c_int>() {
                sig = n;
                start = 1;
            } else {
                // named signal like -TERM, -KILL
                sig = name_to_sig(num_str).unwrap_or(SIGTERM);
                start = 1;
            }
        }
    }

    (sig, args[start..].iter().map(String::as_str).collect())
}

fn name_to_sig(name: &str) -> Option<libc::c_int> {
    match name.to_uppercase().as_str() {
        "HUP" | "SIGHUP" => Some(libc::SIGHUP),
        "INT" | "SIGINT" => Some(libc::SIGINT),
        "QUIT" | "SIGQUIT" => Some(libc::SIGQUIT),
        "KILL" | "SIGKILL" => Some(libc::SIGKILL),
        "TERM" | "SIGTERM" => Some(libc::SIGTERM),
        "STOP" | "SIGSTOP" => Some(libc::SIGSTOP),
        "CONT" | "SIGCONT" => Some(libc::SIGCONT),
        "TSTP" | "SIGTSTP" => Some(libc::SIGTSTP),
        _ => None,
    }
}

/// Wait for a foreground job to finish or stop; updates job table.
pub fn wait_for_job(jid: usize, manager: &mut JobManager) -> Result<i32, ExecError> {
    let pids: Vec<_> = manager.get(jid).map(|j| j.pids.clone()).unwrap_or_default();
    let mut last_code = 0;

    for pid in pids {
        match sys::waitpid_status(pid).map_err(ExecError::Io)? {
            WaitStatus::Exited(c) | WaitStatus::Signaled(c) => {
                last_code = c;
                if let Some(job) = manager.get_mut(jid) {
                    job.state = JobState::Done(c);
                }
            }
            WaitStatus::Stopped(_) => {
                if let Some(job) = manager.get_mut(jid) {
                    job.state = JobState::Stopped;
                }
                if let Some(job) = manager.get(jid) {
                    println!("\n[{}]+ Stopped\t\t\t{}", jid, job.command);
                }
                return Ok(last_code);
            }
            WaitStatus::Continued => {}
        }
    }

    // Clean up done jobs
    manager.remove_done();
    Ok(last_code)
}
