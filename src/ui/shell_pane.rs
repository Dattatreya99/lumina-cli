use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
    },
    Frame,
};

use crate::app::App;
use crate::ui::theme;

/// Render the shell (left) pane.
pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let is_active = app.is_shell_active();

    // Split into output area + input bar
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),    // scrollable output
            Constraint::Length(3), // input line
        ])
        .split(area);

    render_output(f, app, chunks[0], is_active);
    render_input(f, app, chunks[1], is_active);
}

fn render_output(f: &mut Frame, app: &App, area: Rect, active: bool) {
    let shell_name = app.executor.shell.display_name();
    let title = format!(" ⌂ Shell — {} ", shell_name);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme::border_style(active))
        .title(Span::styled(title, theme::title_style(active)));

    // Build lines from shell output buffer
    let mut lines: Vec<Line> = Vec::new();
    for entry in &app.shell_output {
        if entry.starts_with('›') {
            lines.push(Line::from(Span::styled(
                entry.clone(),
                Style::default()
                    .fg(theme::SHELL_ACCENT)
                    .add_modifier(Modifier::BOLD),
            )));
        } else if entry.starts_with("ERR:") || entry.starts_with("Exit code") {
            lines.push(Line::from(Span::styled(
                entry.clone(),
                Style::default().fg(theme::ERROR),
            )));
        } else {
            lines.push(Line::from(Span::styled(
                entry.clone(),
                Style::default().fg(theme::FG),
            )));
        }
    }

    let total_lines = lines.len();
    let inner_height = area.height.saturating_sub(2) as usize; // subtract border

    // scroll_offset=0 means "show the bottom" (latest output).
    // We compute the actual paragraph scroll from that.
    let max_scroll = total_lines.saturating_sub(inner_height);
    let actual_scroll = max_scroll.saturating_sub(app.shell_scroll.min(max_scroll));

    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((actual_scroll as u16, 0));

    f.render_widget(paragraph, area);

    // ─── Scrollbar ───
    if total_lines > inner_height {
        let mut scrollbar_state = ScrollbarState::new(max_scroll)
            .position(actual_scroll);

        let scrollbar = Scrollbar::default()
            .orientation(ScrollbarOrientation::VerticalRight)
            .style(Style::default().fg(theme::MUTED));

        // Render scrollbar in the inner area (inside the block border)
        let scrollbar_area = Rect {
            x: area.x,
            y: area.y,
            width: area.width,
            height: area.height,
        };
        f.render_stateful_widget(scrollbar, scrollbar_area, &mut scrollbar_state);
    }
}

fn render_input(f: &mut Frame, app: &App, area: Rect, active: bool) {
    let cwd_short = shorten_path(&app.executor.cwd.display().to_string());
    let prompt = format!(" {} › ", cwd_short);

    let line = Line::from(vec![
        Span::styled(
            prompt.clone(),
            Style::default()
                .fg(theme::SHELL_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(app.shell_input.clone(), theme::input_style()),
        // Blinking cursor indicator when active
        if active {
            Span::styled("▎", Style::default().fg(theme::ACTIVE_BORDER))
        } else {
            Span::raw("")
        },
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme::border_style(active))
        .title(Span::styled(" Input ", theme::title_style(active)));

    let paragraph = Paragraph::new(line).block(block);
    f.render_widget(paragraph, area);
}

/// Shorten a path for display (show last 2 components).
fn shorten_path(path: &str) -> String {
    let sep = if cfg!(target_os = "windows") {
        '\\'
    } else {
        '/'
    };
    let parts: Vec<&str> = path.split(sep).filter(|s| !s.is_empty()).collect();
    if parts.len() <= 2 {
        return path.to_string();
    }
    format!("…{sep}{}", parts[parts.len() - 2..].join(&sep.to_string()))
}
