use ratatui::style::{Color, Modifier, Style};

pub const BORDER: Color = Color::Rgb(50, 50, 50);
pub const BORDER_FOCUS: Color = Color::Rgb(150, 150, 150);
pub const TEXT: Color = Color::Rgb(235, 235, 235);
pub const DIM: Color = Color::Rgb(130, 130, 130);
pub const OK: Color = Color::Rgb(0, 255, 0);
pub const ERR: Color = Color::Rgb(255, 60, 60);
pub const WARN: Color = Color::Rgb(200, 200, 200);

pub fn title() -> Style {
    Style::default().fg(TEXT).add_modifier(Modifier::BOLD)
}

pub fn eyebrow() -> Style {
    Style::default().fg(DIM)
}

pub fn subtitle() -> Style {
    Style::default().fg(DIM)
}

pub fn panel_title() -> Style {
    Style::default().fg(TEXT).add_modifier(Modifier::BOLD)
}

pub fn border(focused: bool) -> Style {
    if focused {
        Style::default().fg(BORDER_FOCUS)
    } else {
        Style::default().fg(BORDER)
    }
}

pub fn text() -> Style {
    Style::default().fg(TEXT)
}

pub fn dim() -> Style {
    Style::default().fg(DIM)
}

pub fn key() -> Style {
    Style::default().fg(TEXT).add_modifier(Modifier::BOLD)
}

pub fn selected() -> Style {
    Style::default().fg(TEXT).bg(Color::Rgb(40, 40, 45))
}

pub fn ok() -> Style {
    Style::default().fg(OK).add_modifier(Modifier::BOLD)
}

pub fn err() -> Style {
    Style::default().fg(ERR).add_modifier(Modifier::BOLD)
}

pub fn warn() -> Style {
    Style::default().fg(WARN).add_modifier(Modifier::BOLD)
}
