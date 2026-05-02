use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{
        Block, Borders, Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState, Wrap,
    },
    Frame,
};

use crate::ai::types::AiMode;
use crate::app::App;
use crate::ui::theme;

/// Render the AI assistant (right) pane.
pub fn render(f: &mut Frame, app: &App, area: Rect) {
    let is_active = app.is_ai_active();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(3),    // messages / suggestion display
            Constraint::Length(3), // input line
        ])
        .split(area);

    render_messages(f, app, chunks[0], is_active);
    render_input(f, app, chunks[1], is_active);
}

fn render_messages(f: &mut Frame, app: &App, area: Rect, active: bool) {
    let status_indicator = match app.ai_mode {
        AiMode::Idle => "● Idle",
        AiMode::Processing => "◉ Thinking…",
        AiMode::Confirming => "◈ Confirm?",
    };

    let title = format!(" ✦ Lumina AI — {} ", status_indicator);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme::border_style(active))
        .title(Span::styled(title, theme::title_style(active)));

    let mut lines: Vec<Line> = Vec::new();

    // Show message history
    for msg in &app.ai_messages {
        if msg.starts_with("YOU:") {
            lines.push(Line::from(Span::styled(
                msg.clone(),
                Style::default()
                    .fg(theme::AI_ACCENT)
                    .add_modifier(Modifier::BOLD),
            )));
        } else if msg.starts_with("ERR:") {
            lines.push(Line::from(Span::styled(
                msg.clone(),
                Style::default().fg(theme::ERROR),
            )));
        } else {
            lines.push(Line::from(Span::styled(
                msg.clone(),
                Style::default().fg(theme::FG),
            )));
        }
    }

    // Show current suggestion if confirming
    if let Some(ref suggestion) = app.ai_suggestion {
        if app.ai_mode == AiMode::Confirming {
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                "━━━ PROPOSED COMMAND ━━━",
                Style::default()
                    .fg(theme::SEPARATOR)
                    .add_modifier(Modifier::BOLD),
            )));
            lines.push(Line::from(vec![
                Span::styled("  ❯ ", Style::default().fg(theme::SHELL_ACCENT)),
                Span::styled(
                    suggestion.command.clone(),
                    Style::default()
                        .fg(theme::INPUT_TEXT)
                        .add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                format!("  EXPLANATION: {}", suggestion.explanation),
                Style::default().fg(theme::FG),
            )));
            lines.push(Line::raw(""));

            let risk_col = theme::risk_color(&suggestion.risk_level);
            lines.push(Line::from(vec![
                Span::styled("  RISK: ", Style::default().fg(theme::MUTED)),
                Span::styled(
                    suggestion.risk_level.to_uppercase(),
                    Style::default().fg(risk_col).add_modifier(Modifier::BOLD),
                ),
            ]));
            lines.push(Line::raw(""));
            lines.push(Line::from(Span::styled(
                "  [Enter] Execute  ·  [Esc] Cancel",
                Style::default().fg(theme::MUTED),
            )));
        }
    }

    let total_lines = lines.len();
    let inner_height = area.height.saturating_sub(2) as usize;

    // scroll=0 means "show the bottom" (latest messages)
    let max_scroll = total_lines.saturating_sub(inner_height);
    let actual_scroll = max_scroll.saturating_sub(app.ai_scroll.min(max_scroll));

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
    let prompt_text = match app.ai_mode {
        AiMode::Processing => " ◉ Waiting for AI… (Esc to cancel) ",
        AiMode::Confirming => " [Enter] Execute · [Esc] Cancel ",
        AiMode::Idle => " Ask anything… ",
    };

    let line = if app.ai_mode == AiMode::Idle {
        Line::from(vec![
            Span::styled(
                " ✦ ",
                Style::default()
                    .fg(theme::AI_ACCENT)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(app.ai_input.clone(), theme::input_style()),
            if active {
                Span::styled("▎", Style::default().fg(theme::ACTIVE_BORDER))
            } else {
                Span::raw("")
            },
        ])
    } else {
        Line::from(Span::styled(
            prompt_text,
            Style::default().fg(theme::MUTED),
        ))
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(theme::border_style(active))
        .title(Span::styled(" Query ", theme::title_style(active)));

    let paragraph = Paragraph::new(line).block(block);
    f.render_widget(paragraph, area);
}
