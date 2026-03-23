use std::collections::HashMap;
use std::env;

pub struct Env {
    vars: HashMap<String, String>,
    exit_code: i32,
}

impl Env {
    pub fn new() -> Self {
        let mut vars: HashMap<String, String> = env::vars().collect();

        // Increment shell level
        let shlvl = vars
            .get("SHLVL")
            .and_then(|s| s.parse::<i32>().ok())
            .unwrap_or(0);
        vars.insert("SHLVL".to_string(), (shlvl + 1).to_string());

        // Set PWD
        if let Ok(pwd) = env::current_dir() {
            vars.insert("PWD".to_string(), pwd.display().to_string());
        }

        Self {
            vars,
            exit_code: 0,
        }
    }

    pub fn set(&mut self, key: &str, value: String) {
        self.vars.insert(key.to_string(), value);
    }

    pub fn get(&self, key: &str) -> Option<&String> {
        self.vars.get(key)
    }

    pub fn get_vars(&self) -> &HashMap<String, String> {
        &self.vars
    }

    pub fn set_exit_code(&mut self, code: i32) {
        self.exit_code = code;
    }

    pub fn get_exit_code(&self) -> i32 {
        self.exit_code
    }
}
