use crate::error::ShellError;
use std::fs;
use std::os::unix::fs::PermissionsExt;

pub fn run(args: Vec<String>) -> Result<(), ShellError> {
    let mut flag_l = false;
    let mut flag_a = false;
    let mut flag_f = false;
    let mut paths: Vec<String> = Vec::new();

    for arg in &args {
        if arg.starts_with('-') {
            for c in arg.chars().skip(1) {
                match c {
                    'l' => flag_l = true,
                    'a' => flag_a = true,
                    'F' => flag_f = true,
                    _ => return Err(ShellError::InvalidArgument(arg.clone())),
                }
            }
        } else {
            paths.push(arg.clone());
        }
    }

    if paths.is_empty() {
        paths.push(".".to_string());
    }

    for path in &paths {
        list(path, flag_l, flag_a, flag_f)?;
    }
    Ok(())
}

fn list(path: &str, flag_l: bool, flag_a: bool, flag_f: bool) -> Result<(), ShellError> {
    let entries = fs::read_dir(path).map_err(|e| error_kind(e, path.to_string()))?;

    let mut names: Vec<_> = entries
        .filter_map(|e| e.ok())
        .collect();
    names.sort_by_key(|e| e.file_name());

    for entry in names {
        let name = entry.file_name().to_string_lossy().to_string();
        if !flag_a && name.starts_with('.') {
            continue;
        }
        let meta = entry.metadata().map_err(|e| ShellError::IoError(e.to_string()))?;

        if flag_l {
            let perms = meta.permissions().mode();
            let size = meta.len();
            let indicator = get_indicator(&meta, flag_f);
            println!("{} {:>8} {}{}", format_perms(perms), size, name, indicator);
        } else {
            let indicator = get_indicator(&meta, flag_f);
            print!("{}{} ", name, indicator);
        }
    }
    if !flag_l {
        println!();
    }
    Ok(())
}

fn get_indicator(meta: &fs::Metadata, flag_f: bool) -> &'static str {
    if !flag_f {
        return "";
    }
    if meta.is_dir() {
        "/"
    } else if meta.permissions().mode() & 0o111 != 0 {
        "*"
    } else {
        ""
    }
}

fn format_perms(mode: u32) -> String {
    let file_type = if mode & 0o40000 != 0 { 'd' } else { '-' };
    let perms = [
        (0o400, 'r'), (0o200, 'w'), (0o100, 'x'),
        (0o040, 'r'), (0o020, 'w'), (0o010, 'x'),
        (0o004, 'r'), (0o002, 'w'), (0o001, 'x'),
    ];
    let perm_str: String = perms.iter().map(|(bit, c)| if mode & bit != 0 { *c } else { '-' }).collect();
    format!("{}{}", file_type, perm_str)
}

fn error_kind(e: std::io::Error, path: String) -> ShellError {
    match e.kind() {
        std::io::ErrorKind::NotFound         => ShellError::NotFound(path),
        std::io::ErrorKind::PermissionDenied => ShellError::PermissionDenied(path),
        _                                    => ShellError::IoError(e.to_string()),
    }
}
