use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::Path;

const BLUE:  &str = "\x1b[1;34m";
const RESET: &str = "\x1b[0m";

pub fn run(args: &[String], _env: &mut Env) -> Result<i32, ExecError> {
    let mut flag_l = false;
    let mut flag_a = false;
    let mut flag_f = false;
    let mut paths: Vec<String> = Vec::new();

    for arg in args {
        if arg == "-" {
            eprintln!("ls: cannot access '-': No such file or directory");
            return Ok(1);
        }
        if arg.starts_with('-') {
            for c in arg.chars().skip(1) {
                match c {
                    'l' => flag_l = true,
                    'a' => flag_a = true,
                    'F' => flag_f = true,
                    _ => { eprintln!("ls: invalid option -- '{}'", c); return Ok(1); }
                }
            }
        } else {
            paths.push(arg.clone());
        }
    }

    if paths.is_empty() { paths.push(".".to_string()); }

    for path in &paths {
        list(path, flag_l, flag_a, flag_f)?;
    }
    Ok(0)
}

fn colorize(name: &str, meta: &fs::Metadata) -> String {
    if meta.is_dir() { format!("{}{}{}", BLUE, name, RESET) } else { name.to_string() }
}

fn get_indicator(meta: &fs::Metadata, flag_f: bool) -> &'static str {
    if !flag_f { return ""; }
    if meta.is_dir() { "/" }
    else if meta.permissions().mode() & 0o111 != 0 { "*" }
    else { "" }
}

fn list(path: &str, flag_l: bool, flag_a: bool, flag_f: bool) -> Result<(), ExecError> {
    let raw = fs::read_dir(path).map_err(|e| {
        eprintln!("ls: cannot open directory '{}': {}", path, e);
        match e.kind() {
            std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(path.to_string()),
            _ => ExecError::Io(e),
        }
    })?;

    let mut entries: Vec<(String, fs::Metadata)> = raw
        .filter_map(|e| e.ok())
        .filter(|e| flag_a || !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|e| e.metadata().ok().map(|m| (e.file_name().to_string_lossy().to_string(), m)))
        .collect();

    entries.sort_by(|(a, _), (b, _)| {
        a.to_lowercase().trim_start_matches('.').cmp(b.to_lowercase().trim_start_matches('.'))
    });

    let mut all: Vec<(String, fs::Metadata)> = Vec::new();
    if flag_a {
        for dot in &[".", ".."] {
            if let Ok(m) = fs::metadata(Path::new(path).join(dot)) {
                all.push((dot.to_string(), m));
            }
        }
    }
    all.extend(entries);

    if flag_l {
        let total: u64 = all.iter().map(|(_, m)| m.blocks()).sum::<u64>() / 2;
        if total != 0 {println!("total {}", total);}
        for (name, meta) in &all {
            let mode  = meta.permissions().mode();
            let date  = format_time(meta.modified().map_err(ExecError::Io)?);
            println!("{} {:>2} {} {} {:>5} {} {}{}",
                format_perms(mode), meta.nlink(),
                get_username(meta.uid()), get_groupname(meta.gid()),
                meta.len(), date,
                colorize(name, meta), get_indicator(meta, flag_f));
        }
    } else {
        let display: Vec<String> = all.iter()
            .map(|(name, meta)| format!("{}{}", colorize(name, meta), get_indicator(meta, flag_f)))
            .collect();
        print_columns(&display);
    }

    Ok(())
}

fn print_columns(names: &[String]) {
    if names.is_empty() { return; }
    let term_width = get_term_width();
    let max_len = names.iter().map(|n| visible_len(n)).max().unwrap_or(0) + 2;
    let cols = (term_width / max_len).max(1);
    let rows = (names.len() + cols - 1) / cols;
    for row in 0..rows {
        for col in 0..cols {
            let i = col * rows + row;
            if i >= names.len() { break; }
            let is_last = col + 1 >= cols || (col + 1) * rows + row >= names.len();
            let pad = if is_last { 0 } else { max_len - visible_len(&names[i]) };
            print!("{}{}", names[i], " ".repeat(pad));
        }
        println!();
    }
}

fn visible_len(s: &str) -> usize {
    let mut len = 0;
    let mut in_escape = false;
    for c in s.chars() {
        if c == '\x1b' { in_escape = true; }
        else if in_escape { if c == 'm' { in_escape = false; } }
        else { len += 1; }
    }
    len
}

fn get_term_width() -> usize {
    unsafe {
        let mut ws: libc::winsize = std::mem::zeroed();
        if libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &mut ws) == 0 && ws.ws_col > 0 {
            return ws.ws_col as usize;
        }
    }
    80
}

fn format_perms(mode: u32) -> String {
    let ft = if mode & 0o40000 != 0 { 'd' } else { '-' };
    let bits = [(0o400,'r'),(0o200,'w'),(0o100,'x'),(0o040,'r'),(0o020,'w'),(0o010,'x'),(0o004,'r'),(0o002,'w'),(0o001,'x')];
    let s: String = bits.iter().map(|(b,c)| if mode & b != 0 { *c } else { '-' }).collect();
    format!("{}{}", ft, s)
}

fn format_time(mtime: std::time::SystemTime) -> String {
    let secs = mtime.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    let (_, mo, d, h, mi) = epoch_to_datetime(secs);
    let months = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
    format!("{} {:>2} {:02}:{:02}", months[mo as usize - 1], d, h, mi)
}

fn epoch_to_datetime(secs: u64) -> (u64, u64, u64, u64, u64) {
    let mi = (secs % 3600) / 60;
    let h  = (secs % 86400) / 3600;
    let mut days = secs / 86400;
    let mut y = 1970u64;
    loop {
        let dy = if is_leap(y) { 366 } else { 365 };
        if days < dy { break; }
        days -= dy; y += 1;
    }
    let months = [31u64, if is_leap(y) { 29 } else { 28 }, 31,30,31,30,31,31,30,31,30,31];
    let mut mo = 1u64;
    for dm in months { if days < dm { break; } days -= dm; mo += 1; }
    (y, mo, days + 1, h, mi)
}

fn is_leap(y: u64) -> bool { (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 }

fn get_username(uid: u32) -> String {
    unsafe {
        let pw = libc::getpwuid(uid);
        if pw.is_null() { return uid.to_string(); }
        std::ffi::CStr::from_ptr((*pw).pw_name).to_string_lossy().to_string()
    }
}

fn get_groupname(gid: u32) -> String {
    unsafe {
        let gr = libc::getgrgid(gid);
        if gr.is_null() { return gid.to_string(); }
        std::ffi::CStr::from_ptr((*gr).gr_name).to_string_lossy().to_string()
    }
}
