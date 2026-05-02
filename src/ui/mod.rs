pub mod ai_pane;
pub mod shell_pane;
pub mod theme;

use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

/// Top-level render: draws the status bar and the two side-by-side panes.
pub fn render(f: &mut Frame, app: &App) {
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1), // top status bar
            Constraint::Min(5),   // main dual-pane area
            Constraint::Length(1), // bottom help bar
        ])
        .split(f.size());

    render_status_bar(f, app, root[0]);
    render_panes(f, app, root[1]);
    render_help_bar(f, app, root[2]);
}

fn render_status_bar(f: &mut Frame, app: &App, area: Rect) {
    let shell_name = app.executor.shell.display_name();
    let cwd = app.executor.cwd.display().to_string();

    let line = Line::from(vec![
        Span::styled(
            " LUMINA ",
            Style::default()
                .fg(theme::BG)
                .bg(theme::AI_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {}  ", shell_name),
            Style::default()
                .fg(theme::BG)
                .bg(theme::SHELL_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("  {}  ", cwd),
            Style::default().fg(theme::MUTED),
        ),
    ]);

    let bar = Paragraph::new(line)
        .style(Style::default().bg(theme::INPUT_BG));
    f.render_widget(bar, area);
}

fn render_panes(f: &mut Frame, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(50), // shell
            Constraint::Percentage(50), // AI
        ])
        .split(area);

    shell_pane::render(f, app, chunks[0]);
    ai_pane::render(f, app, chunks[1]);
}

fn render_help_bar(f: &mut Frame, _app: &App, area: Rect) {
    let line = Line::from(vec![
        Span::styled(" Tab", Style::default().fg(theme::ACTIVE_BORDER).add_modifier(Modifier::BOLD)),
        Span::styled(" Pane  ", Style::default().fg(theme::MUTED)),
        Span::styled("↑↓", Style::default().fg(theme::ACTIVE_BORDER).add_modifier(Modifier::BOLD)),
        Span::styled(" History  ", Style::default().fg(theme::MUTED)),
        Span::styled("PgUp/Dn", Style::default().fg(theme::ACTIVE_BORDER).add_modifier(Modifier::BOLD)),
        Span::styled(" Scroll  ", Style::default().fg(theme::MUTED)),
        Span::styled("Home/End", Style::default().fg(theme::ACTIVE_BORDER).add_modifier(Modifier::BOLD)),
        Span::styled(" Top/Btm  ", Style::default().fg(theme::MUTED)),
        Span::styled("Ctrl+S", Style::default().fg(theme::ACTIVE_BORDER).add_modifier(Modifier::BOLD)),
        Span::styled(" Shell  ", Style::default().fg(theme::MUTED)),
        Span::styled("Ctrl+C", Style::default().fg(theme::ACTIVE_BORDER).add_modifier(Modifier::BOLD)),
        Span::styled(" Quit", Style::default().fg(theme::MUTED)),
    ]);

    let bar = Paragraph::new(line)
        .style(Style::default().bg(theme::INPUT_BG));
    f.render_widget(bar, area);
}
