use crate::error::ExecError;
use crate::util::env::Env;
use std::fs;
use std::os::unix::fs::{FileTypeExt, MetadataExt, PermissionsExt};
use std::path::Path;

const BLUE:    &str = "\x1b[1;34m";  // directory
const CYAN:    &str = "\x1b[1;36m";  // symlink
const GREEN:   &str = "\x1b[1;32m";  // executable
const MAGENTA: &str = "\x1b[1;35m";  // socket
const YELLOW:  &str = "\x1b[33;40m"; // pipe/fifo
const RESET:   &str = "\x1b[0m";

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

struct Entry {
    name: String,
    meta: fs::Metadata,
    link_target: Option<String>,
    dir: std::path::PathBuf,
}

fn read_entries(path: &str, flag_a: bool) -> Result<Vec<Entry>, ExecError> {
    let raw = fs::read_dir(path).map_err(|e| {
        eprintln!("ls: cannot open directory '{}': {}", path, e);
        match e.kind() {
            std::io::ErrorKind::PermissionDenied => ExecError::PermissionDenied(path.to_string()),
            _ => ExecError::Io(e),
        }
    })?;

    let mut entries: Vec<Entry> = raw
        .filter_map(|e| e.ok())
        .filter(|e| flag_a || !e.file_name().to_string_lossy().starts_with('.'))
        .filter_map(|e| {
            let name = e.file_name().to_string_lossy().to_string();
            let full = Path::new(path).join(&name);
            let meta = fs::symlink_metadata(&full).ok()?;
            let link_target = if meta.file_type().is_symlink() {
                fs::read_link(&full).ok().map(|t| t.to_string_lossy().to_string())
            } else {
                None
            };
            Some(Entry { name, meta, link_target, dir: Path::new(path).to_path_buf() })
        })
        .collect();

    entries.sort_by(|a, b| {
        a.name.to_lowercase().trim_start_matches('.').cmp(b.name.to_lowercase().trim_start_matches('.'))
    });

    let mut all: Vec<Entry> = Vec::new();
    if flag_a {
        for dot in &[".", ".."] {
            if let Ok(m) = fs::symlink_metadata(Path::new(path).join(dot)) {
                all.push(Entry { name: dot.to_string(), meta: m, link_target: None, dir: Path::new(path).to_path_buf() });
            }
        }
    }
    all.extend(entries);
    Ok(all)
}

fn colorize(entry: &Entry) -> String {
    let ft = entry.meta.file_type();
    if ft.is_dir() {
        format!("{}{}{}", BLUE, entry.name, RESET)
    } else if ft.is_symlink() {
        format!("{}{}{}", CYAN, entry.name, RESET)
    } else if ft.is_socket() {
        format!("{}{}{}", MAGENTA, entry.name, RESET)
    } else if ft.is_fifo() {
        format!("{}{}{}", YELLOW, entry.name, RESET)
    } else if entry.meta.permissions().mode() & 0o111 != 0 {
        format!("{}{}{}", GREEN, entry.name, RESET)
    } else {
        entry.name.clone()
    }
}

fn get_indicator(entry: &Entry, flag_f: bool, long: bool) -> &'static str {
    if !flag_f { return ""; }
    let ft = entry.meta.file_type();
    if ft.is_symlink() {
        if long { "" } else { "@" }
    } else if ft.is_dir() { "/" }
    else if ft.is_fifo() { "|" }
    else if ft.is_socket() { "=" }
    else if entry.meta.permissions().mode() & 0o111 != 0 { "*" }
    else { "" }
}

fn get_target_indicator(entry: &Entry, flag_f: bool) -> &'static str {
    if !flag_f || entry.link_target.is_none() { return ""; }
    if let Some(ref target) = entry.link_target {
        let resolved = if Path::new(target).is_absolute() {
            Path::new(target).to_path_buf()
        } else {
            entry.dir.join(target)
        };
        if let Ok(meta) = fs::metadata(&resolved) {
            let ft = meta.file_type();
            if ft.is_dir() { return "/"; }
            if ft.is_fifo() { return "|"; }
            if ft.is_socket() { return "="; }
            if meta.permissions().mode() & 0o111 != 0 { return "*"; }
        } else {
            // fs::metadata follows symlinks but sockets/pipes may fail — try symlink_metadata
            if let Ok(meta) = fs::symlink_metadata(&resolved) {
                let ft = meta.file_type();
                if ft.is_fifo() { return "|"; }
                if ft.is_socket() { return "="; }
            }
        }
    }
    ""
}

fn list(path: &str, flag_l: bool, flag_a: bool, flag_f: bool) -> Result<(), ExecError> {
    let all = read_entries(path, flag_a)?;

    if flag_l {
        let total: u64 = all.iter().map(|e| e.meta.blocks()).sum::<u64>() / 2;
        if total != 0 { println!("total {}", total); }

        // compute max size width for alignment
        let max_size = all.iter().map(|e| e.meta.len()).max().unwrap_or(0);
        let size_width = max_size.to_string().len().max(1);

        for entry in &all {
            let mode  = entry.meta.permissions().mode();
            let ft    = entry.meta.file_type();
            let date  = format_time(entry.meta.modified().map_err(ExecError::Io)?);
            let type_char = if ft.is_dir() { 'd' }
                else if ft.is_symlink() { 'l' }
                else if ft.is_block_device() { 'b' }
                else if ft.is_char_device() { 'c' }
                else if ft.is_fifo() { 'p' }
                else if ft.is_socket() { 's' }
                else { '-' };

            let link_part = if let Some(ref target) = entry.link_target {
                format!(" -> {}{}", target, get_target_indicator(entry, flag_f))
            } else {
                String::new()
            };

            println!("{}{} {:>2} {} {} {:>width$} {} {}{}{}",
                type_char,
                format_perms(mode, ft.is_symlink()),
                entry.meta.nlink(),
                get_username(entry.meta.uid()),
                get_groupname(entry.meta.gid()),
                entry.meta.len(),
                date,
                colorize(entry),
                get_indicator(entry, flag_f, true),
                link_part,
                width = size_width,
            );
        }
    } else {
        let display: Vec<String> = all.iter()
            .map(|e| format!("{}{}", colorize(e), get_indicator(e, flag_f, false)))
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

fn format_perms(mode: u32, is_link: bool) -> String {
    if is_link {
        return "rwxrwxrwx".to_string();
    }
    let mut bits = Vec::with_capacity(9);
    // owner
    bits.push(if mode & 0o400 != 0 { 'r' } else { '-' });
    bits.push(if mode & 0o200 != 0 { 'w' } else { '-' });
    bits.push(if mode & 0o4000 != 0 {
        if mode & 0o100 != 0 { 's' } else { 'S' }
    } else if mode & 0o100 != 0 { 'x' } else { '-' });
    // group
    bits.push(if mode & 0o040 != 0 { 'r' } else { '-' });
    bits.push(if mode & 0o020 != 0 { 'w' } else { '-' });
    bits.push(if mode & 0o2000 != 0 {
        if mode & 0o010 != 0 { 's' } else { 'S' }
    } else if mode & 0o010 != 0 { 'x' } else { '-' });
    // other
    bits.push(if mode & 0o004 != 0 { 'r' } else { '-' });
    bits.push(if mode & 0o002 != 0 { 'w' } else { '-' });
    bits.push(if mode & 0o1000 != 0 {
        if mode & 0o001 != 0 { 't' } else { 'T' }
    } else if mode & 0o001 != 0 { 'x' } else { '-' });
    bits.into_iter().collect()
}

fn format_time(mtime: std::time::SystemTime) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let secs = mtime.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
    let (year, mo, d, h, mi) = epoch_to_datetime(secs);
    let (cur_year, _, _, _, _) = epoch_to_datetime(now);
    let months = ["Jan","Feb","Mar","Apr","May","Jun","Jul","Aug","Sep","Oct","Nov","Dec"];
    let month_str = months[mo as usize - 1];
    // if older than ~6 months (different year), show year instead of time
    if year != cur_year {
        format!("{} {:>2}  {}", month_str, d, year)
    } else {
        format!("{} {:>2} {:02}:{:02}", month_str, d, h, mi)
    }
}

fn epoch_to_datetime(secs: u64) -> (u64, u64, u64, u64, u64) {
    let mi = (secs % 3600) / 60;
    let h  = (secs % 86400) / 3600 + 1;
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
