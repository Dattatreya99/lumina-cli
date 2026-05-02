use crate::ai::types::{AiMode, CommandSuggestion};
use crate::shell::executor::Executor;
use crate::shell::history::History;

/// Which pane currently has keyboard focus.
#[derive(Debug, Clone, PartialEq)]
pub enum ActivePane {
    Shell,
    Ai,
}

/// Central application state.
pub struct App {
    pub active_pane: ActivePane,

    // ─── Shell pane ───
    pub shell_input: String,
    pub shell_output: Vec<String>,
    pub shell_scroll: usize,
    pub shell_history: History,
    pub executor: Executor,

    // ─── AI pane ───
    pub ai_input: String,
    pub ai_mode: AiMode,
    pub ai_suggestion: Option<CommandSuggestion>,
    pub ai_messages: Vec<String>,
    pub ai_scroll: usize,

    /// Flag to signal the main loop to quit.
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        let executor = Executor::new();
        let shell_name = executor.shell.display_name();
        let cwd = executor.cwd.display().to_string();

        Self {
            active_pane: ActivePane::Shell,

            shell_input: String::new(),
            shell_output: vec![
                format!("Welcome to Lumina ✦  — {} shell", shell_name),
                format!("Working directory: {}", cwd),
                String::from("Type commands below. Press Tab to switch to the AI pane."),
                String::new(),
            ],
            shell_scroll: 0,
            shell_history: History::new(200),
            executor,

            ai_input: String::new(),
            ai_mode: AiMode::Idle,
            ai_suggestion: None,
            ai_messages: vec![
                String::from("Lumina AI is ready."),
                String::from("Ask me anything in natural language and I'll suggest a command."),
                String::new(),
            ],
            ai_scroll: 0,

            should_quit: false,
        }
    }

    pub fn is_shell_active(&self) -> bool {
        self.active_pane == ActivePane::Shell
    }

    pub fn is_ai_active(&self) -> bool {
        self.active_pane == ActivePane::Ai
    }

    pub fn toggle_pane(&mut self) {
        self.active_pane = match self.active_pane {
            ActivePane::Shell => ActivePane::Ai,
            ActivePane::Ai => ActivePane::Shell,
        };
    }

    /// Execute a command in the shell pane and push the result to the output buffer.
    pub fn execute_shell_command(&mut self, cmd: String) {
        if cmd.trim().is_empty() {
            return;
        }

        // Log the command with a prompt marker
        self.shell_output
            .push(format!("› {}", cmd));

        // Execute
        match self.executor.run(&cmd) {
            Ok(output) => {
                for line in output.lines() {
                    self.shell_output.push(line.to_string());
                }
            }
            Err(err) => {
                for line in err.lines() {
                    self.shell_output.push(format!("ERR: {}", line));
                }
            }
        }

        self.shell_output.push(String::new()); // blank separator
        self.shell_history.push(cmd);
        // Auto-scroll to bottom after command execution
        self.shell_scroll_to_bottom();
    }

    /// Toggle between available shells (cmd↔powershell on Windows, bash↔zsh↔sh on Unix).
    pub fn toggle_shell(&mut self) {
        self.executor.shell = self.executor.shell.next();
        self.shell_output.push(format!(
            "Switched to {} shell.",
            self.executor.shell.display_name()
        ));
        self.shell_scroll_to_bottom();
    }

    // ─── Scroll controls ─────────────────────────────────────────────

    /// Scroll the shell output up by `n` lines.
    pub fn shell_scroll_up(&mut self, n: usize) {
        self.shell_scroll = self.shell_scroll.saturating_add(n);
        // Clamp to max
        let max = self.shell_output.len().saturating_sub(1);
        self.shell_scroll = self.shell_scroll.min(max);
    }

    /// Scroll the shell output down by `n` lines (towards latest).
    pub fn shell_scroll_down(&mut self, n: usize) {
        self.shell_scroll = self.shell_scroll.saturating_sub(n);
    }

    /// Jump to the bottom of the shell output.
    pub fn shell_scroll_to_bottom(&mut self) {
        self.shell_scroll = 0;
    }

    /// Scroll the AI messages up by `n` lines.
    pub fn ai_scroll_up(&mut self, n: usize) {
        self.ai_scroll = self.ai_scroll.saturating_add(n);
        let max = self.ai_messages.len().saturating_sub(1);
        self.ai_scroll = self.ai_scroll.min(max);
    }

    /// Scroll the AI messages down by `n` lines (towards latest).
    pub fn ai_scroll_down(&mut self, n: usize) {
        self.ai_scroll = self.ai_scroll.saturating_sub(n);
    }

    /// Jump to the bottom of the AI messages.
    pub fn ai_scroll_to_bottom(&mut self) {
        self.ai_scroll = 0;
    }
}
