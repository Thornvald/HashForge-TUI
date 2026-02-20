use crate::app::App;
use crate::types::{Dialog, FocusPanel, InputField, PathTarget};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if app.dialog.is_some() {
        handle_dialog_key(app, key);
        return;
    }

    if key.code == KeyCode::Tab && key.modifiers.contains(KeyModifiers::SHIFT) {
        app.focus_prev_panel();
        return;
    }

    match key.code {
        KeyCode::Char('q') => {
            app.should_quit = true;
            return;
        }
        KeyCode::Char('?') => {
            app.dialog = Some(Dialog::Help);
            return;
        }
        KeyCode::Tab | KeyCode::Right => {
            app.focus_next_panel();
            return;
        }
        KeyCode::BackTab | KeyCode::Left => {
            app.focus_prev_panel();
            return;
        }
        _ => {}
    }

    match app.focus_panel {
        FocusPanel::Inputs => handle_inputs(app, key),
        FocusPanel::Result => handle_result(app, key),
        FocusPanel::Logs => handle_logs(app, key),
    }

    match key.code {
        KeyCode::Char('h') => app.start_job(),
        KeyCode::Char('a') => app.cycle_algorithm(),
        KeyCode::Char('m') => app.toggle_mode(),
        KeyCode::Char('x') => app.clear(),
        KeyCode::Char('e') => app.export_report(),
        KeyCode::Char('y') => {
            if let Some(text) = app.summary_to_clipboard_text() {
                match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(text)) {
                    Ok(_) => app.flash_temp("Copied summary"),
                    Err(_) => app.flash_temp("Clipboard failed"),
                }
            } else {
                app.flash_temp("No result to copy");
            }
        }
        _ => {}
    }
}

fn handle_inputs(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Down => app.input_next(),
        KeyCode::Up => app.input_prev(),
        KeyCode::Enter => match app.input_field {
            InputField::Mode => app.toggle_mode(),
            InputField::Algorithm => app.cycle_algorithm(),
            InputField::PathA => open_picker(app, PathTarget::A),
            InputField::PathB => open_picker(app, PathTarget::B),
        },
        KeyCode::Char('1') => open_picker(app, PathTarget::A),
        KeyCode::Char('2') => open_picker(app, PathTarget::B),
        KeyCode::Char('f') => {
            if matches!(app.mode, crate::types::CompareMode::Files) {
                if app.input_field == InputField::PathA {
                    open_picker(app, PathTarget::A);
                } else {
                    open_picker(app, PathTarget::B);
                }
            }
        }
        KeyCode::Char('d') => {
            if matches!(app.mode, crate::types::CompareMode::Directories) {
                if app.input_field == InputField::PathA {
                    open_picker(app, PathTarget::A);
                } else {
                    open_picker(app, PathTarget::B);
                }
            }
        }
        KeyCode::Char('v') => {
            let target = if matches!(app.input_field, InputField::PathA) {
                PathTarget::A
            } else {
                PathTarget::B
            };
            let value = match target {
                PathTarget::A => app.left_path.clone(),
                PathTarget::B => app.right_path.clone(),
            };
            app.dialog = Some(Dialog::PathInput { target, value });
        }
        _ => {}
    }
}

fn open_picker(app: &mut App, target: PathTarget) {
    if let Some(path) = pick_path(app.mode) {
        app.set_path(target, path.to_string_lossy().to_string());
    } else {
        let value = match target {
            PathTarget::A => app.left_path.clone(),
            PathTarget::B => app.right_path.clone(),
        };
        app.dialog = Some(Dialog::PathInput { target, value });
    }
}

#[cfg(any(target_os = "windows", target_os = "macos"))]
fn pick_path(mode: crate::types::CompareMode) -> Option<std::path::PathBuf> {
    match mode {
        crate::types::CompareMode::Files => rfd::FileDialog::new().pick_file(),
        crate::types::CompareMode::Directories => rfd::FileDialog::new().pick_folder(),
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn pick_path(_mode: crate::types::CompareMode) -> Option<std::path::PathBuf> {
    None
}

fn handle_result(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Down | KeyCode::Char('j') => app.result_next(),
        KeyCode::Up | KeyCode::Char('k') => app.result_prev(),
        _ => {}
    }
}

fn handle_logs(_app: &mut App, _key: KeyEvent) {}

fn handle_dialog_key(app: &mut App, key: KeyEvent) {
    let Some(dialog) = app.dialog.clone() else {
        return;
    };

    match dialog {
        Dialog::Help => {
            app.dialog = None;
        }
        Dialog::PathInput { target, mut value } => match key.code {
            KeyCode::Esc => app.dialog = None,
            KeyCode::Enter => {
                let trimmed = value.trim().to_string();
                if !trimmed.is_empty() {
                    app.set_path(target, trimmed);
                }
                app.dialog = None;
            }
            KeyCode::Backspace => {
                value.pop();
                app.dialog = Some(Dialog::PathInput { target, value });
            }
            KeyCode::Char(c) => {
                value.push(c);
                app.dialog = Some(Dialog::PathInput { target, value });
            }
            _ => {
                app.dialog = Some(Dialog::PathInput { target, value });
            }
        },
    }
}
