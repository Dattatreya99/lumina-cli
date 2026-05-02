mod ai;
mod app;
mod event;
mod safety;
mod shell;
mod ui;

use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Load .env
    dotenv::dotenv().ok();

    // ─── Terminal setup ───
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;
    terminal.clear()?;

    // ─── App state ───
    let mut app = app::App::new();

    // ─── AI result channel ───
    let (ai_tx, mut ai_rx) =
        mpsc::channel::<Result<ai::types::CommandSuggestion, String>>(4);

    // ─── Main loop ───
    loop {
        // Render
        terminal.draw(|f| ui::render(f, &app))?;

        // Poll for events (key input or AI results)
        let evt = event::poll_event(&mut ai_rx).await;

        // Process the event; may return a prompt to send to AI
        if let Some(prompt) = event::handle_event(&mut app, evt) {
            let tx = ai_tx.clone();
            tokio::spawn(async move {
                let result = ai::client::query_ai(&prompt).await;
                let _ = tx
                    .send(result.map_err(|e| e.to_string()))
                    .await;
            });
        }

        if app.should_quit {
            break;
        }
    }

    // ─── Cleanup ───
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    Ok(())
}