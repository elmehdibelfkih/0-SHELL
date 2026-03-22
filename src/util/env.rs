use std::collections::HashMap;
use std::env;

/// Manages the shell's environment, including variables and the last exit code.
pub struct Env {
    /// Stores environment variables.
    /// In the future, this could distinguish between shell variables and exported environment variables.
    vars: HashMap<String, String>,
    exit_code: i32,
}

impl Env {
    /// Creates a new `Env` instance, inheriting all environment variables from the parent process.
    pub fn new() -> Self {
        let vars = env::vars().collect();
        Self {
            vars,
            exit_code: 0,
        }
    }

    /// Sets a variable in the environment.
    ///
    /// # Arguments
    ///
    /// * `key` - The name of the variable.
    /// * `value` - The value of the variable.
    pub fn set(&mut self, key: &str, value: String) {
        self.vars.insert(key.to_string(), value);
    }

    /// Gets a variable from the environment.
    ///
    /// # Arguments
    ///
    /// * `key` - The name of the variable to retrieve.
    ///
    /// # Returns
    ///
    /// An `Option` containing the value of the variable if it exists.
    pub fn get(&self, key: &str) -> Option<&String> {
        self.vars.get(key)
    }

    /// Returns a reference to the internal HashMap of environment variables.
    /// This is useful for passing the environment to child processes.
    pub fn get_vars(&self) -> &HashMap<String, String> {
        &self.vars
    }

    /// Sets the exit code of the last executed command.
    pub fn set_exit_code(&mut self, code: i32) {
        self.exit_code = code;
    }

    /// Gets the exit code of the last executed command.
    pub fn get_exit_code(&self) -> i32 {
        self.exit_code
    }
}
