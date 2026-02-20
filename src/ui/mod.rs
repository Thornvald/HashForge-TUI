pub mod theme;
pub mod starfield;

use crate::app::App;
use crate::types::{CompareMode, Dialog, FocusPanel, InputField, ItemStatus};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap};
use ratatui::Frame;

pub fn draw(f: &mut Frame, app: &App) {
    let area = f.area();

    starfield::draw_starfield(f, area, app.tick);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(8),
            Constraint::Length(1),
        ])
        .split(area);

    draw_header(f, chunks[0], app);
    draw_body(f, chunks[1], app);
    draw_footer(f, chunks[2], app);

    if let Some(dialog) = &app.dialog {
        draw_dialog(f, area, app, dialog);
    }
}

fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let orbit_l = ["<>", "()", "[]", "{}", "/\\", "\\/"];
    let orbit_r = ["::", "..", "--", "==", "~~", "++"];
    let a = orbit_l[(app.tick as usize / 5) % orbit_l.len()];
    let b = orbit_r[(app.tick as usize / 7 + 2) % orbit_r.len()];
    let pulse = [".", "o", "O", "@", "O", "o"];
    let p = pulse[(app.tick as usize / 3) % pulse.len()];

    let text = vec![
        Line::from(vec![Span::styled(
            "  HASH & COMPARE DESK",
            theme::eyebrow(),
        )]),
        Line::from(vec![Span::styled(
            format!("  {}{} H a s h F o r g e {}{}", a, p, p, b),
            theme::title(),
        )]),
        Line::from(vec![Span::styled(
            format!("  {}", app.status_text()),
            theme::subtitle(),
        )]),
    ];

    f.render_widget(Paragraph::new(text), area);
}

fn draw_body(f: &mut Frame, area: Rect, app: &App) {
    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(area);

    draw_inputs(f, cols[0], app);

    let right = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(cols[1]);

    draw_results(f, right[0], app);
    draw_logs(f, right[1], app);
}

fn draw_inputs(f: &mut Frame, area: Rect, app: &App) {
    let focused_panel = app.focus_panel == FocusPanel::Inputs;
    let block = Block::default()
        .title(Span::styled(" Inputs ", theme::panel_title()))
        .borders(Borders::ALL)
        .border_style(theme::border(focused_panel));

    let inner = block.inner(area);
    f.render_widget(block, area);

    let rows = vec![
        ("Mode", app.mode.label().to_string(), InputField::Mode),
        ("Path A", app.left_path.clone(), InputField::PathA),
        ("Path B", app.right_path.clone(), InputField::PathB),
        (
            "Algorithm",
            app.algorithm.label().to_string(),
            InputField::Algorithm,
        ),
    ];

    let mut lines = Vec::new();
    for (label, value, field) in rows {
        let selected = focused_panel && app.input_field == field;
        let style = if selected {
            theme::selected()
        } else {
            theme::text()
        };

        let rendered = if value.is_empty() {
            "<empty>".to_string()
        } else {
            value
        };

        lines.push(Line::from(vec![
            Span::styled(format!("{:<10}", format!("{}:", label)), theme::dim()),
            Span::styled(rendered, style),
        ]));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(vec![
        Span::styled(" H ", theme::key()),
        Span::styled("Compare  ", theme::dim()),
        Span::styled("A ", theme::key()),
        Span::styled("Algo  ", theme::dim()),
        Span::styled("M ", theme::key()),
        Span::styled("Mode", theme::dim()),
    ]));
    lines.push(Line::from(vec![
        Span::styled(" 1/2 ", theme::key()),
        Span::styled("Pick A/B  ", theme::dim()),
        Span::styled(" V ", theme::key()),
        Span::styled("Manual path input", theme::dim()),
    ]));
    lines.push(Line::from(vec![
        Span::styled(" F ", theme::key()),
        Span::styled("File picker  ", theme::dim()),
        Span::styled(" D ", theme::key()),
        Span::styled("Folder picker", theme::dim()),
    ]));

    f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
}

fn draw_results(f: &mut Frame, area: Rect, app: &App) {
    let focused_panel = app.focus_panel == FocusPanel::Result;
    let block = Block::default()
        .title(Span::styled(" Results ", theme::panel_title()))
        .borders(Borders::ALL)
        .border_style(theme::border(focused_panel));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let Some(result) = &app.result else {
        let placeholder = Paragraph::new(vec![
            Line::from(Span::styled(
                "No comparison yet. Press H to run.",
                theme::dim(),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Tip: switch to Directory mode to compare whole trees.",
                theme::dim(),
            )),
        ]);
        f.render_widget(placeholder, inner);
        return;
    };

    let mut items = Vec::new();
    items.push(ListItem::new(Line::from(vec![
        Span::styled("Summary: ", theme::dim()),
        Span::styled(result.summary_line(), theme::text()),
    ])));
    items.push(ListItem::new(Line::from("")));

    for (idx, item) in result.items.iter().enumerate().take(200) {
        let icon = match item.status {
            ItemStatus::Match => ("MATCH", theme::ok()),
            ItemStatus::Different => ("DIFF", theme::warn()),
            ItemStatus::MissingLeft => ("MISS-L", theme::warn()),
            ItemStatus::MissingRight => ("MISS-R", theme::warn()),
            ItemStatus::Error => ("ERR", theme::err()),
        };

        let row_style = if focused_panel && idx == app.selected_result_row {
            theme::selected().add_modifier(Modifier::BOLD)
        } else {
            Style::default()
        };

        items.push(ListItem::new(Line::from(vec![
            Span::styled(format!("[{}] ", icon.0), icon.1),
            Span::styled(&item.relative_path, theme::text().patch(row_style)),
        ])));
    }

    f.render_widget(List::new(items), inner);
}

fn draw_logs(f: &mut Frame, area: Rect, app: &App) {
    let focused_panel = app.focus_panel == FocusPanel::Logs;
    let block = Block::default()
        .title(Span::styled(" Logs ", theme::panel_title()))
        .borders(Borders::ALL)
        .border_style(theme::border(focused_panel));
    let inner = block.inner(area);
    f.render_widget(block, area);

    let height = inner.height.saturating_sub(1) as usize;
    let start = app.logs.len().saturating_sub(height.max(1));

    let lines: Vec<ListItem> = app
        .logs
        .iter()
        .skip(start)
        .map(|l| ListItem::new(Line::from(Span::styled(l, theme::dim()))))
        .collect();

    f.render_widget(List::new(lines), inner);
}

fn draw_footer(f: &mut Frame, area: Rect, app: &App) {
    let message = if let Some(msg) = &app.flash {
        if app.tick < app.flash_until {
            Line::from(vec![Span::styled(format!(" {} ", msg), theme::ok())])
        } else {
            footer_hints()
        }
    } else {
        footer_hints()
    };

    f.render_widget(Paragraph::new(message), area);
}

fn footer_hints() -> Line<'static> {
    Line::from(vec![
        Span::styled(" [Tab] ", theme::key()),
        Span::styled("Panels  ", theme::dim()),
        Span::styled("[Enter] ", theme::key()),
        Span::styled("Select  ", theme::dim()),
        Span::styled("[H] ", theme::key()),
        Span::styled("Hash/Compare  ", theme::dim()),
        Span::styled("[E] ", theme::key()),
        Span::styled("Export JSON  ", theme::dim()),
        Span::styled("[Y] ", theme::key()),
        Span::styled("Copy summary  ", theme::dim()),
        Span::styled("[?] ", theme::key()),
        Span::styled("Help  ", theme::dim()),
        Span::styled("[Q] ", theme::key()),
        Span::styled("Quit", theme::dim()),
    ])
}

fn draw_dialog(f: &mut Frame, area: Rect, app: &App, dialog: &Dialog) {
    let popup = centered_rect(78, 50, area);
    f.render_widget(Clear, popup);

    match dialog {
        Dialog::Help => {
            let block = Block::default()
                .title(Span::styled(" Help ", theme::panel_title()))
                .borders(Borders::ALL)
                .border_style(theme::border(true));
            let inner = block.inner(popup);
            f.render_widget(block, popup);

            let lines = vec![
                Line::from(Span::styled("HashForge Controls", theme::title())),
                Line::from(""),
                Line::from("Tab/Shift+Tab, Left/Right: change focused panel"),
                Line::from("Up/Down: move selection in focused panel"),
                Line::from("Enter: activate focused input"),
                Line::from("H: run hash/compare"),
                Line::from("M: toggle file/dir mode"),
                Line::from("A: cycle hash algorithm"),
                Line::from("1 / 2: pick left/right path"),
                Line::from("V: manually type current path"),
                Line::from("E: export JSON report"),
                Line::from("Y: copy result summary"),
                Line::from("X: clear result + logs"),
                Line::from("Q: quit"),
                Line::from(""),
                Line::from(Span::styled("Press any key to close help.", theme::dim())),
            ];

            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), inner);
        }
        Dialog::PathInput { target, value } => {
            let side = match target {
                crate::types::PathTarget::A => "Path A",
                crate::types::PathTarget::B => "Path B",
            };
            let mode_hint = match app.mode {
                CompareMode::Files => "(file path)",
                CompareMode::Directories => "(directory path)",
            };

            let block = Block::default()
                .title(Span::styled(
                    format!(" Enter {} manually {} ", side, mode_hint),
                    theme::panel_title(),
                ))
                .borders(Borders::ALL)
                .border_style(theme::border(true));
            let inner = block.inner(popup);
            f.render_widget(block, popup);

            let lines = vec![
                Line::from(Span::styled(
                    "Type path and press Enter. Esc cancels.",
                    theme::dim(),
                )),
                Line::from(""),
                Line::from(Span::styled(value, theme::selected())),
            ];
            f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
        }
    }
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
