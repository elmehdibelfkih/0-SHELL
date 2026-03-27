use std::fs::OpenOptions;
use std::os::unix::io::IntoRawFd;

use crate::ast::node::{Redirection, RedirType};
use crate::error::ExecError;
use crate::util::expand_word;
use crate::sys::{close, dup, dup2};
use crate::util::env::Env;

pub fn apply_redirections(
    redirects: &[Redirection],
    env: &Env,
) -> Result<Vec<(i32, i32)>, ExecError> {
    let mut saved: Vec<(i32, i32)> = Vec::new();

    for redir in redirects {
        if redir.kind == RedirType::HereDoc {
            continue;
        }

        let target = expand_word(&redir.target, env);

        let fd = redir.fd.map(|n| n as i32).unwrap_or(match redir.kind {
            RedirType::In => 0,
            _ => 1,
        });

        let file_fd = match redir.kind {
            RedirType::In => OpenOptions::new()
                .read(true)
                .open(&target)
                .map_err(|e| ExecError::BadRedirection(format!("{}: {}", target, e)))?,
            RedirType::Out => OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(&target)
                .map_err(|e| ExecError::BadRedirection(format!("{}: {}", target, e)))?,
            RedirType::Append => OpenOptions::new()
                .write(true)
                .create(true)
                .append(true)
                .open(&target)
                .map_err(|e| ExecError::BadRedirection(format!("{}: {}", target, e)))?,
            RedirType::HereDoc => unreachable!(),
        }
        .into_raw_fd();

        // Only save the original fd once per fd number — subsequent redirects
        // on the same fd must not overwrite the saved original.
        if !saved.iter().any(|&(_, orig)| orig == fd) {
            let saved_fd = dup(fd).map_err(|e| {
                restore_redirections(std::mem::take(&mut saved));
                close(file_fd).ok();
                ExecError::Io(e)
            })?;
            saved.push((saved_fd, fd));
        }

        if let Err(e) = dup2(file_fd, fd).and_then(|_| close(file_fd)) {
            restore_redirections(std::mem::take(&mut saved));
            return Err(ExecError::Io(e));
        }
    }

    Ok(saved)
}

pub fn restore_redirections(saved: Vec<(i32, i32)>) {
    for (saved_fd, original_fd) in saved.into_iter().rev() {
        dup2(saved_fd, original_fd).ok();
        close(saved_fd).ok();
    }
}
