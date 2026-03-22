use std::collections::HashMap;
use std::env;

pub struct Env {
    vars: HashMap<String, String>,
    exit_code: i32,
}

impl Env {
    pub fn new() -> Self {
        let vars: HashMap<String, String> = env::vars().collect();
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
