use crate::util::env::Env;
use std::collections::HashSet;
use std::fs;
use std::os::unix::fs::PermissionsExt;

/// Searches for executable commands in the PATH that match a given prefix.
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
