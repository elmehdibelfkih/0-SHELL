use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::path::Path;

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    if args.is_empty() {
        eprintln!("rm: missing operand");
        return Ok(1);
    }
    let flag_r = args[0] == "-r";
    let targets = if flag_r { &args[1..] } else { &args[..] };

    if targets.is_empty() {
        eprintln!("rm: missing operand");
        return Ok(1);
    }

    let cwd = std::env::current_dir().unwrap_or_default();

    for target in targets {
        if target == "." || target == ".." {
            eprintln!("rm: '{}' may not be removed", target);
            return Ok(1);
        }
        // resolve to canonical path and block if it resolves to cwd or its parent
        if let Ok(canonical) = Path::new(target).canonicalize() {
            if canonical == cwd {
                eprintln!("rm: refusing to remove '{}': would delete current directory", target);
                return Ok(1);
            }
            if cwd.starts_with(&canonical) {
                eprintln!("rm: refusing to remove '{}': would delete a parent of current directory", target);
                return Ok(1);
            }
        }
        match fs::metadata(target) {
            Err(e) => {
                match e.kind() {
                    std::io::ErrorKind::PermissionDenied => eprintln!("rm: cannot remove '{}': Permission denied", target),
                    std::io::ErrorKind::NotFound         => eprintln!("rm: cannot remove '{}': No such file or directory", target),
                    _                                    => eprintln!("rm: {}: {}", target, e),
                }
                return Ok(1);
            }
            Ok(meta) => {
                if meta.is_dir() {
                    if !flag_r {
                        eprintln!("rm: cannot remove '{}': Is a directory", target);
                        return Ok(1);
                    }
                    if let Err(e) = fs::remove_dir_all(target) {
                        match e.kind() {
                            std::io::ErrorKind::PermissionDenied => eprintln!("rm: cannot remove '{}': Permission denied", target),
                            _                                    => eprintln!("rm: {}: {}", target, e),
                        }
                        return Ok(1);
                    }
                } else if let Err(e) = fs::remove_file(target) {
                    match e.kind() {
                        std::io::ErrorKind::PermissionDenied => eprintln!("rm: cannot remove '{}': Permission denied", target),
                        _                                    => eprintln!("rm: {}: {}", target, e),
                    }
                    return Ok(1);
                }
            }
        }
    }
    Ok(0)
}
