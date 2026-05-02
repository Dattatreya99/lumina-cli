use ratatui::style::{Color, Modifier, Style};

// ─── Color Palette ───────────────────────────────────────────────────────

/// Background for pane content areas.
pub const BG: Color = Color::Rgb(18, 18, 24);

/// Slightly lighter background for input bars.
pub const INPUT_BG: Color = Color::Rgb(28, 28, 38);

/// Default text.
pub const FG: Color = Color::Rgb(200, 200, 215);

/// Muted/secondary text.
pub const MUTED: Color = Color::Rgb(100, 100, 120);

/// Active/focused border.
pub const ACTIVE_BORDER: Color = Color::Rgb(80, 200, 255);

/// Inactive border.
pub const INACTIVE_BORDER: Color = Color::Rgb(55, 55, 70);

/// Shell prompt accent (green).
pub const SHELL_ACCENT: Color = Color::Rgb(80, 250, 160);

/// AI pane accent (cyan/purple).
pub const AI_ACCENT: Color = Color::Rgb(140, 130, 255);

/// User input text color.
pub const INPUT_TEXT: Color = Color::Rgb(255, 220, 100);

/// Risk: low.
pub const RISK_LOW: Color = Color::Rgb(80, 250, 160);
/// Risk: medium.
pub const RISK_MED: Color = Color::Rgb(255, 200, 60);
/// Risk: high.
pub const RISK_HIGH: Color = Color::Rgb(255, 80, 80);

/// Error text.
pub const ERROR: Color = Color::Rgb(255, 90, 90);

/// Success text.
#[allow(dead_code)]
pub const SUCCESS: Color = Color::Rgb(80, 250, 160);

/// Separator / horizontal rule color.
pub const SEPARATOR: Color = Color::Rgb(55, 55, 70);

// ─── Style helpers ───────────────────────────────────────────────────────

pub fn border_style(active: bool) -> Style {
    if active {
        Style::default().fg(ACTIVE_BORDER)
    } else {
        Style::default().fg(INACTIVE_BORDER)
    }
}

pub fn title_style(active: bool) -> Style {
    if active {
        Style::default()
            .fg(ACTIVE_BORDER)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(MUTED)
    }
}

pub fn input_style() -> Style {
    Style::default().fg(INPUT_TEXT)
}

pub fn risk_color(level: &str) -> Color {
    match level.to_lowercase().as_str() {
        "low" => RISK_LOW,
        "medium" | "med" => RISK_MED,
        "high" => RISK_HIGH,
        _ => MUTED,
    }
}
