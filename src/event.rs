use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use std::time::Duration;
use tokio::sync::mpsc;

use crate::ai::types::{AiMode, CommandSuggestion};
use crate::app::{ActivePane, App};

/// Events produced by the event handler for the main loop.
pub enum AppEvent {
    /// A key was pressed.
    Key(KeyEvent),
    /// The AI background task returned a result.
    AiResult(Result<CommandSuggestion, String>),
    /// Periodic tick for UI refresh.
    Tick,
}

/// Processes an `AppEvent` and mutates `App` state accordingly.
/// Returns a `Some(prompt)` if an AI query should be spawned.
pub fn handle_event(app: &mut App, evt: AppEvent) -> Option<String> {
    match evt {
        AppEvent::Tick => None,

        AppEvent::AiResult(result) => {
            match result {
                Ok(suggestion) => {
                    app.ai_messages.push(format!(
                        "💡 Suggestion: {}",
                        suggestion.command
                    ));
                    app.ai_suggestion = Some(suggestion);
                    app.ai_mode = AiMode::Confirming;
                }
                Err(err) => {
                    app.ai_messages.push(format!("ERR: {}", err));
                    app.ai_mode = AiMode::Idle;
                }
            }
            // Auto-scroll AI pane to bottom on new content
            app.ai_scroll_to_bottom();
            None
        }

        AppEvent::Key(key) => {
            // Ignore key release events (Windows sends Press + Release)
            if key.kind != KeyEventKind::Press {
                return None;
            }

            // ─── Global keybindings ───
            // Ctrl+C → quit
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                app.should_quit = true;
                return None;
            }

            // Tab → switch pane
            if key.code == KeyCode::Tab {
                app.toggle_pane();
                return None;
            }

            // Ctrl+S → toggle shell type
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('s') {
                app.toggle_shell();
                return None;
            }

            // ─── Pane-specific keybindings ───
            match app.active_pane {
                ActivePane::Shell => handle_shell_key(app, key),
                ActivePane::Ai => handle_ai_key(app, key),
            }
        }
    }
}

/// Handle a keypress in the shell pane.
fn handle_shell_key(app: &mut App, key: KeyEvent) -> Option<String> {
    match key.code {
        KeyCode::Enter => {
            let cmd = app.shell_input.drain(..).collect::<String>();
            app.execute_shell_command(cmd);
            app.shell_history.reset_cursor();
        }
        KeyCode::Char(c) => {
            app.shell_input.push(c);
            app.shell_history.reset_cursor();
        }
        KeyCode::Backspace => {
            app.shell_input.pop();
        }
        KeyCode::Up => {
            if let Some(prev) = app.shell_history.up() {
                app.shell_input = prev.to_string();
            }
        }
        KeyCode::Down => {
            match app.shell_history.down() {
                Some(next) => app.shell_input = next.to_string(),
                None => app.shell_input.clear(),
            }
        }
        KeyCode::PageUp => {
            app.shell_scroll_up(5);
        }
        KeyCode::PageDown => {
            app.shell_scroll_down(5);
        }
        KeyCode::Home => {
            // Jump to top of output
            app.shell_scroll = app.shell_output.len().saturating_sub(1);
        }
        KeyCode::End => {
            app.shell_scroll_to_bottom();
        }
        _ => {}
    }
    None
}

/// Handle a keypress in the AI pane. Returns `Some(prompt)` to trigger an AI query.
fn handle_ai_key(app: &mut App, key: KeyEvent) -> Option<String> {
    match app.ai_mode {
        AiMode::Idle => match key.code {
            KeyCode::Enter => {
                if !app.ai_input.is_empty() {
                    let prompt = app.ai_input.drain(..).collect::<String>();
                    app.ai_messages.push(format!("YOU: {}", prompt));
                    app.ai_mode = AiMode::Processing;
                    app.ai_messages
                        .push(String::from("⏳ Querying AI…"));
                    app.ai_scroll_to_bottom();
                    return Some(prompt);
                }
            }
            KeyCode::Char(c) => {
                app.ai_input.push(c);
            }
            KeyCode::Backspace => {
                app.ai_input.pop();
            }
            KeyCode::PageUp => {
                app.ai_scroll_up(5);
            }
            KeyCode::PageDown => {
                app.ai_scroll_down(5);
            }
            KeyCode::Home => {
                app.ai_scroll = app.ai_messages.len().saturating_sub(1);
            }
            KeyCode::End => {
                app.ai_scroll_to_bottom();
            }
            _ => {}
        },

        AiMode::Processing => {
            if key.code == KeyCode::Esc {
                app.ai_mode = AiMode::Idle;
                app.ai_messages
                    .push(String::from("AI request cancelled."));
            }
        }

        AiMode::Confirming => match key.code {
            KeyCode::Enter => {
                // Approve: inject the command into the shell pane
                if let Some(suggestion) = app.ai_suggestion.take() {
                    app.ai_messages.push(format!(
                        "✓ Executing: {}",
                        suggestion.command
                    ));
                    app.execute_shell_command(suggestion.command);
                }
                app.ai_mode = AiMode::Idle;
            }
            KeyCode::Esc => {
                app.ai_suggestion = None;
                app.ai_mode = AiMode::Idle;
                app.ai_messages
                    .push(String::from("✗ Command rejected."));
            }
            _ => {}
        },
    }
    None
}

/// Poll for terminal events and AI results, returning an `AppEvent`.
///
/// This is called from the main loop. It uses `tokio::select!` to listen
/// to both crossterm key events and the AI result channel concurrently.
pub async fn poll_event(
    ai_rx: &mut mpsc::Receiver<Result<CommandSuggestion, String>>,
) -> AppEvent {
    // We use a short tick interval so the UI stays responsive
    let tick = Duration::from_millis(33); // ~30 fps

    tokio::select! {
        // Check for AI results (non-blocking)
        result = ai_rx.recv() => {
            match result {
                Some(r) => AppEvent::AiResult(r),
                None => AppEvent::Tick, // channel closed, treat as tick
            }
        }

        // Check for terminal key events
        _ = tokio::task::spawn_blocking(move || {
            event::poll(tick)
        }) => {
            // If there's an event ready, read it
            if event::poll(Duration::from_millis(0)).unwrap_or(false) {
                if let Ok(Event::Key(key)) = event::read() {
                    return AppEvent::Key(key);
                }
            }
            AppEvent::Tick
        }
    }
}
