use std::collections::HashMap;
use std::env;

pub struct Env {
    exported: HashMap<String, String>,
    local: HashMap<String, String>,
    exit_code: i32,
}

impl Env {
    pub fn new() -> Self {
        let mut exported: HashMap<String, String> = env::vars().collect();

        let shlvl = exported
            .get("SHLVL")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        exported.insert("SHLVL".to_string(), (shlvl + 1).to_string());

        if let Ok(pwd) = env::current_dir() {
            exported.insert("PWD".to_string(), pwd.display().to_string());
        }

        Self {
            exported,
            local: HashMap::new(),
            exit_code: 0,
        }
    }

    /// Set a shell-local variable (not visible to child processes).
    pub fn set(&mut self, key: &str, value: String) {
        self.local.insert(key.to_string(), value);
    }

    /// Set and immediately export a variable (visible to child processes).
    pub fn export(&mut self, key: &str, value: String) {
        self.local.remove(key);
        self.exported.insert(key.to_string(), value);
    }

    /// Mark an existing local variable as exported, or no-op if already exported.
    pub fn export_name(&mut self, key: &str) {
        if let Some(value) = self.local.remove(key) {
            self.exported.insert(key.to_string(), value);
        }
    }

    /// Remove a variable from both maps.
    pub fn remove(&mut self, key: &str) {
        self.local.remove(key);
        self.exported.remove(key);
    }

    /// Look up a variable: local shadows exported.
    pub fn get(&self, key: &str) -> Option<&String> {
        self.local.get(key).or_else(|| self.exported.get(key))
    }

    /// Returns only exported variables — used to build the envp for execve.
    pub fn get_exported(&self) -> &HashMap<String, String> {
        &self.exported
    }

    /// Returns both maps merged (local wins). Used by `set` builtin to list all vars.
    pub fn get_all(&self) -> HashMap<&str, &str> {
        let mut all: HashMap<&str, &str> = self
            .exported
            .iter()
            .map(|(k, v)| (k.as_str(), v.as_str()))
            .collect();
        for (k, v) in &self.local {
            all.insert(k.as_str(), v.as_str());
        }
        all
    }

    pub fn set_exit_code(&mut self, code: i32) {
        self.exit_code = code;
    }

    pub fn get_exit_code(&self) -> i32 {
        self.exit_code
    }
}
