/// Stores command history for the shell pane with up/down recall.
pub struct History {
    entries: Vec<String>,
    /// Current position when navigating; `None` means we're at the live input.
    cursor: Option<usize>,
    max_entries: usize,
}

impl History {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            cursor: None,
            max_entries,
        }
    }

    /// Record a command. Resets the navigation cursor.
    pub fn push(&mut self, cmd: String) {
        if cmd.trim().is_empty() {
            return;
        }
        // Avoid consecutive duplicates
        if self.entries.last().map(|s| s.as_str()) != Some(cmd.trim()) {
            self.entries.push(cmd.trim().to_string());
            if self.entries.len() > self.max_entries {
                self.entries.remove(0);
            }
        }
        self.cursor = None;
    }

    /// Navigate up (older). Returns the command string if available.
    pub fn up(&mut self) -> Option<&str> {
        if self.entries.is_empty() {
            return None;
        }
        let new_cursor = match self.cursor {
            None => self.entries.len().saturating_sub(1),
            Some(c) => c.saturating_sub(1),
        };
        self.cursor = Some(new_cursor);
        Some(&self.entries[new_cursor])
    }

    /// Navigate down (newer). Returns `None` when back at the live input line.
    pub fn down(&mut self) -> Option<&str> {
        match self.cursor {
            None => None,
            Some(c) => {
                if c + 1 >= self.entries.len() {
                    self.cursor = None;
                    None
                } else {
                    self.cursor = Some(c + 1);
                    Some(&self.entries[c + 1])
                }
            }
        }
    }

    /// Reset navigation cursor (e.g., when user starts typing).
    pub fn reset_cursor(&mut self) {
        self.cursor = None;
    }
}
