use std::path::PathBuf;
use std::process::Command;

use crate::safety;

/// Determines which shell to use based on the OS.
#[derive(Debug, Clone, PartialEq)]
pub enum ShellKind {
    Cmd,
    PowerShell,
    Bash,
    Zsh,
    Sh,
}

impl ShellKind {
    /// Detect the default shell for the current platform.
    pub fn detect() -> Self {
        if cfg!(target_os = "windows") {
            // Default to PowerShell on Windows; cmd is fallback
            ShellKind::PowerShell
        } else if cfg!(target_os = "macos") {
            ShellKind::Zsh
        } else {
            ShellKind::Bash
        }
    }

    /// Cycle to the next shell variant (for toggling with a keybinding).
    pub fn next(&self) -> Self {
        if cfg!(target_os = "windows") {
            match self {
                ShellKind::Cmd => ShellKind::PowerShell,
                ShellKind::PowerShell => ShellKind::Cmd,
                other => other.clone(),
            }
        } else {
            match self {
                ShellKind::Bash => ShellKind::Zsh,
                ShellKind::Zsh => ShellKind::Sh,
                ShellKind::Sh => ShellKind::Bash,
                other => other.clone(),
            }
        }
    }

    pub fn display_name(&self) -> &'static str {
        match self {
            ShellKind::Cmd => "CMD",
            ShellKind::PowerShell => "PowerShell",
            ShellKind::Bash => "Bash",
            ShellKind::Zsh => "Zsh",
            ShellKind::Sh => "Sh",
        }
    }

    /// Build a `Command` that runs `cmd_str` through this shell.
    fn build_command(&self, cmd_str: &str) -> Command {
        match self {
            ShellKind::Cmd => {
                let mut c = Command::new("cmd");
                c.args(["/C", cmd_str]);
                c
            }
            ShellKind::PowerShell => {
                let mut c = Command::new("powershell");
                c.args(["-NoProfile", "-Command", cmd_str]);
                c
            }
            ShellKind::Bash => {
                let mut c = Command::new("bash");
                c.args(["-c", cmd_str]);
                c
            }
            ShellKind::Zsh => {
                let mut c = Command::new("zsh");
                c.args(["-c", cmd_str]);
                c
            }
            ShellKind::Sh => {
                let mut c = Command::new("sh");
                c.args(["-c", cmd_str]);
                c
            }
        }
    }
}

/// Executes shell commands, tracks the working directory, and validates safety.
pub struct Executor {
    pub cwd: PathBuf,
    pub shell: ShellKind,
}

impl Executor {
    pub fn new() -> Self {
        Self {
            cwd: std::env::current_dir().unwrap_or_else(|_| {
                if cfg!(target_os = "windows") {
                    PathBuf::from("C:\\")
                } else {
                    PathBuf::from("/")
                }
            }),
            shell: ShellKind::detect(),
        }
    }

    /// Execute a command string. Returns the combined stdout+stderr output.
    pub fn run(&mut self, cmd_str: &str) -> Result<String, String> {
        let trimmed = cmd_str.trim();
        if trimmed.is_empty() {
            return Ok(String::new());
        }

        // --- Safety check ---
        if let Err(msg) = safety::validate_command(trimmed) {
            return Err(msg);
        }

        // --- Handle `cd` specially (it must change our tracked cwd) ---
        if let Some(dir) = self.parse_cd(trimmed) {
            return self.change_dir(&dir);
        }

        // --- Regular command execution ---
        let mut cmd = self.shell.build_command(trimmed);
        cmd.current_dir(&self.cwd);

        let output = cmd
            .output()
            .map_err(|e| format!("Failed to start process: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let combined = format!("{}{}", stdout, stderr);

        if output.status.success() {
            Ok(if combined.trim().is_empty() {
                "Done.".to_string()
            } else {
                combined
            })
        } else {
            Err(format!("Exit code {}:\n{}", output.status, combined))
        }
    }

    /// Parse a `cd <dir>` command. Returns `Some(target)` if this is a cd, else `None`.
    fn parse_cd(&self, cmd: &str) -> Option<String> {
        let lower = cmd.to_lowercase();
        // Matches: cd <path>, cd, Set-Location <path>
        if lower == "cd" || lower == "cd ~" {
            // Go home
            return Some(dirs_home().unwrap_or_else(|| ".".to_string()));
        }
        if let Some(rest) = lower.strip_prefix("cd ") {
            return Some(rest.trim().to_string());
        }
        None
    }

    fn change_dir(&mut self, dir: &str) -> Result<String, String> {
        let target = if dir == "-" {
            // For simplicity, treat "cd -" as staying put
            self.cwd.clone()
        } else {
            self.cwd.join(dir)
        };

        let canonical = target
            .canonicalize()
            .map_err(|e| format!("Cannot access '{}': {}", dir, e))?;

        if canonical.is_dir() {
            self.cwd = canonical.clone();
            Ok(format!("{}", self.cwd.display()))
        } else {
            Err(format!("'{}' is not a directory", dir))
        }
    }
}

/// Return the user's home directory as a String.
fn dirs_home() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        std::env::var("USERPROFILE").ok()
    }
    #[cfg(not(target_os = "windows"))]
    {
        std::env::var("HOME").ok()
    }
}
