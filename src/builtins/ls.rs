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

    if paths.is_empty() {
        paths.push(".".to_string());
    }

    for path in &paths {
        list(path, flag_l, flag_a, flag_f)?;
    }
    Ok(0)
}

fn print_entry(name: &str, meta: &fs::Metadata, flag_l: bool, flag_f: bool) -> Result<(), ExecError> {
    let colored = if meta.is_dir() { format!("{}{}{}", BLUE, name, RESET) } else { name.to_string() };
    let indicator = get_indicator(meta, flag_f);

    if flag_l {
        let mode  = meta.permissions().mode();
        let nlink = meta.nlink();
        let size  = meta.len();
        let owner = get_username(meta.uid());
        let group = get_groupname(meta.gid());
        let date  = format_time(meta.modified().map_err(ExecError::Io)?);
        println!("{} {:>2} {} {} {:>5} {} {}{}",
            format_perms(mode), nlink, owner, group, size, date, colored, indicator);
    } else {
        print!("{}{}  ", colored, indicator);
    }
    Ok(())
}

fn list(path: &str, flag_l: bool, flag_a: bool, flag_f: bool) -> Result<(), ExecError> {
    let entries = fs::read_dir(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(path.to_string()),
        _ => ExecError::Io(e),
    })?;

    let mut entries: Vec<_> = entries.filter_map(|e| e.ok()).collect();
    entries.sort_by(|a, b| {
        let a = a.file_name().to_string_lossy().to_lowercase();
        let b = b.file_name().to_string_lossy().to_lowercase();
        a.trim_start_matches('.').cmp(b.trim_start_matches('.'))
    });

    if flag_l {
        let mut total: u64 = entries.iter()
            .filter(|e| flag_a || !e.file_name().to_string_lossy().starts_with('.'))
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.blocks())
            .sum::<u64>();
        if flag_a {
            for dot in &[".", ".."] {
                if let Ok(m) = fs::metadata(Path::new(path).join(dot)) {
                    total += m.blocks();
                }
            }
        }
        println!("total {}", total / 2);
    }

    if flag_a {
        for dot in &[".", ".."] {
            let meta = fs::metadata(Path::new(path).join(dot)).map_err(ExecError::Io)?;
            print_entry(dot, &meta, flag_l, flag_f)?;
        }
    }

    for entry in &entries {
        let name = entry.file_name().to_string_lossy().to_string();
        if !flag_a && name.starts_with('.') { continue; }
        let meta = entry.metadata().map_err(ExecError::Io)?;
        print_entry(&name, &meta, flag_l, flag_f)?;
    }

    if !flag_l { println!(); }
    Ok(())
}

fn get_indicator(meta: &fs::Metadata, flag_f: bool) -> &'static str {
    if !flag_f { return ""; }
    if meta.is_dir() { "/" }
    else if meta.permissions().mode() & 0o111 != 0 { "*" }
    else { "" }
}

fn format_perms(mode: u32) -> String {
    let ft = if mode & 0o40000 != 0 { 'd' } else { '-' };
    let bits = [
        (0o400,'r'),(0o200,'w'),(0o100,'x'),
        (0o040,'r'),(0o020,'w'),(0o010,'x'),
        (0o004,'r'),(0o002,'w'),(0o001,'x'),
    ];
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
    for dm in months {
        if days < dm { break; }
        days -= dm; mo += 1;
    }
    (y, mo, days + 1, h, mi)
}

fn is_leap(y: u64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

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
