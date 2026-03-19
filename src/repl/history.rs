pub struct History {
    entries: Vec<String>,
    current_index: usize,
}

impl History {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            current_index: 0,
        }
    }

    pub fn add(&mut self, command: String) {
        self.entries.push(command);
        self.current_index = self.entries.len();
    }

    pub fn get_previous(&mut self) -> Option<String> {
        if self.current_index > 0 {
            self.current_index -= 1;
            Some(self.entries[self.current_index].clone())
        } else {
            None
        }
    }
}