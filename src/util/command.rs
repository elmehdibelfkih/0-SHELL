use crate::util::env::Env;
use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Resolve a command name to an executable path.
/// - Absolute/relative paths (contain '/') are returned as-is if executable.
/// - Plain names are searched in PATH directories.
/// Returns `None` if not found or not executable.
pub fn resolve_command(name: &str, env: &Env) -> Option<String> {
    let is_executable = |p: &Path| -> bool {
        p.is_file()
            && fs::metadata(p)
                .map(|m| m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
    };

    if name.contains('/') {
        let p = Path::new(name);
        return if is_executable(p) {
            Some(name.to_string())
        } else {
            None
        };
    }

    let path_var = env
        .get("PATH")
        .map(String::as_str)
        .unwrap_or("/usr/bin:/bin");
    for dir in path_var.split(':') {
        let candidate = Path::new(dir).join(name);
        if is_executable(&candidate) {
            return Some(candidate.to_string_lossy().into_owned());
        }
    }
    None
}

pub fn find_command_completions(prefix: &str, env: &Env) -> Vec<String> {
    let mut completions = HashSet::new(); // Use a HashSet to avoid duplicates

    if let Some(path_var) = env.get("PATH") {
        for dir in path_var.split(':') {
            let Ok(entries) = fs::read_dir(dir) else {
                continue;
            };

            for entry in entries.flatten() {
                if let Some(file_name) = entry.file_name().to_str() {
                    if file_name.starts_with(prefix) {
                        if let Ok(metadata) = entry.metadata() {
                            // Check if the file is executable
                            let perms = metadata.permissions();
                            if !metadata.is_dir() && (perms.mode() & 0o111 != 0) {
                                completions.insert(file_name.to_string());
                            }
                        }
                    }
                }
            }
        }
    }

    let mut sorted_completions: Vec<_> = completions.into_iter().collect();
    sorted_completions.sort();
    sorted_completions
}
