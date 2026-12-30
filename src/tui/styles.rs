use ratatui::style::{Color, Modifier, Style};

pub const ACCENT: Color = Color::Indexed(212);
pub const SUBTLE: Color = Color::Indexed(241);
pub const DANGER: Color = Color::Indexed(196);
pub const GOOD: Color = Color::Indexed(42);
pub const HEADER_FG: Color = Color::Indexed(230);

pub fn title_style() -> Style {
    Style::default()
        .fg(HEADER_FG)
        .bg(ACCENT)
        .add_modifier(Modifier::BOLD)
}

pub fn help_style() -> Style {
    Style::default().fg(SUBTLE)
}

pub fn status_style() -> Style {
    Style::default().fg(GOOD)
}

pub fn error_style() -> Style {
    Style::default().fg(DANGER).add_modifier(Modifier::BOLD)
}

pub fn label_style() -> Style {
    Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
}

pub fn focused_label_style() -> Style {
    Style::default()
        .fg(ACCENT)
        .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
}

pub fn detail_header_style() -> Style {
    Style::default()
        .fg(HEADER_FG)
        .bg(ACCENT)
        .add_modifier(Modifier::BOLD)
}

pub fn meta_style() -> Style {
    Style::default().fg(SUBTLE)
}
