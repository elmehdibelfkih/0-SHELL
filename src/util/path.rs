use std::fs;
use std::path::{Path, PathBuf};

pub fn find_completions(line: &str) -> Vec<String> {
    let (dir_to_search, part_to_match) = split_path_and_part(line);

    let Ok(entries) = fs::read_dir(&dir_to_search) else {
        return Vec::new();
    };

    let mut completions = Vec::new();
    for entry in entries.flatten() {
        if let Some(file_name) = entry.file_name().to_str() {
            if file_name.starts_with(&part_to_match) {
                let mut full = dir_to_search.join(file_name).to_string_lossy().to_string();
                if full.starts_with("./") {
                    full = full[2..].to_string();
                }
                if entry.file_type().map_or(false, |ft| ft.is_dir()) {
                    full.push('/');
                }
                completions.push(full);
            }
        }
    }
    completions
}

fn split_path_and_part(line: &str) -> (PathBuf, String) {
    let last_word = line.split_whitespace().last().unwrap_or("");
    let path = Path::new(last_word);

    let (dir, part) = if let Some(parent) = path.parent() {
        let dir = if parent.as_os_str().is_empty() {
            PathBuf::from(".")
        } else {
            parent.to_path_buf()
        };
        let part = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        (dir, part)
    } else {
        (PathBuf::from("."), last_word.to_string())
    };

    (dir, part)
}
