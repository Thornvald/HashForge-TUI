use crate::hashing;
use crate::report;
use crate::types::{
    CompareMode, CompareResult, Dialog, FocusPanel, HashAlgorithm, InputField, ItemStatus,
    JobState, PathTarget, WorkerEvent,
};
use chrono::Local;
use std::path::PathBuf;
use tokio::sync::mpsc;

pub struct App {
    pub focus_panel: FocusPanel,
    pub input_field: InputField,
    pub dialog: Option<Dialog>,
    pub mode: CompareMode,
    pub algorithm: HashAlgorithm,
    pub left_path: String,
    pub right_path: String,
    pub logs: Vec<String>,
    pub result: Option<CompareResult>,
    pub selected_result_row: usize,
    pub job_state: JobState,
    pub event_rx: Option<mpsc::UnboundedReceiver<WorkerEvent>>,
    pub tick: u64,
    pub should_quit: bool,
    pub flash: Option<String>,
    pub flash_until: u64,
}

impl App {
    pub fn new() -> Self {
        Self {
            focus_panel: FocusPanel::Inputs,
            input_field: InputField::Mode,
            dialog: None,
            mode: CompareMode::Files,
            algorithm: HashAlgorithm::Sha256,
            left_path: String::new(),
            right_path: String::new(),
            logs: vec!["HashForge ready. Set paths and press H to hash/compare.".to_string()],
            result: None,
            selected_result_row: 0,
            job_state: JobState::Idle,
            event_rx: None,
            tick: 0,
            should_quit: false,
            flash: None,
            flash_until: 0,
        }
    }

    pub fn focus_next_panel(&mut self) {
        self.focus_panel = self.focus_panel.next();
    }

    pub fn focus_prev_panel(&mut self) {
        self.focus_panel = self.focus_panel.prev();
    }

    pub fn input_next(&mut self) {
        self.input_field = self.input_field.next();
    }

    pub fn input_prev(&mut self) {
        self.input_field = self.input_field.prev();
    }

    pub fn result_next(&mut self) {
        if let Some(r) = &self.result {
            if !r.items.is_empty() {
                self.selected_result_row = (self.selected_result_row + 1).min(r.items.len() - 1);
            }
        }
    }

    pub fn result_prev(&mut self) {
        self.selected_result_row = self.selected_result_row.saturating_sub(1);
    }

    pub fn clear(&mut self) {
        self.result = None;
        self.selected_result_row = 0;
        self.logs.clear();
        self.logs
            .push("Cleared previous comparison state.".to_string());
        self.job_state = JobState::Idle;
    }

    pub fn push_log(&mut self, line: impl Into<String>) {
        let stamped = format!("[{}] {}", Local::now().format("%H:%M:%S"), line.into());
        self.logs.push(stamped);
        if self.logs.len() > 3000 {
            self.logs.drain(0..500);
        }
    }

    pub fn toggle_mode(&mut self) {
        self.mode = self.mode.toggle();
        self.push_log(format!("Mode set to {}", self.mode.label()));
    }

    pub fn cycle_algorithm(&mut self) {
        self.algorithm = self.algorithm.cycle();
        self.push_log(format!("Algorithm set to {}", self.algorithm.label()));
    }

    pub fn set_path(&mut self, target: PathTarget, path: String) {
        match target {
            PathTarget::A => self.left_path = path,
            PathTarget::B => self.right_path = path,
        }
    }

    pub fn start_job(&mut self) {
        if self.job_state == JobState::Running {
            return;
        }

        let left = self.left_path.trim();
        let right = self.right_path.trim();
        if left.is_empty() || right.is_empty() {
            self.push_log("Set both paths before starting compare.");
            self.flash_temp("Missing path(s)");
            return;
        }

        let left_path = PathBuf::from(left);
        let right_path = PathBuf::from(right);
        if !left_path.exists() {
            self.push_log(format!("Left path not found: {}", left_path.display()));
            self.flash_temp("Left path missing");
            return;
        }
        if !right_path.exists() {
            self.push_log(format!("Right path not found: {}", right_path.display()));
            self.flash_temp("Right path missing");
            return;
        }

        let (tx, rx) = mpsc::unbounded_channel();
        self.event_rx = Some(rx);
        self.job_state = JobState::Running;
        self.result = None;
        self.selected_result_row = 0;

        let mode = self.mode;
        let algorithm = self.algorithm;

        self.push_log(format!(
            "Starting compare: {} using {}",
            mode.label(),
            algorithm.label()
        ));

        tokio::task::spawn_blocking(move || {
            let tx_log = tx.clone();
            let result = hashing::run_compare(mode, algorithm, left_path, right_path, |line| {
                let _ = tx_log.send(WorkerEvent::Log(line));
            })
            .map_err(|e| e.to_string());

            let _ = tx.send(WorkerEvent::Finished(result));
        });
    }

    pub fn poll_worker(&mut self) {
        let mut buffered = Vec::new();
        if let Some(rx) = &mut self.event_rx {
            while let Ok(msg) = rx.try_recv() {
                buffered.push(msg);
            }
        }

        for msg in buffered {
            match msg {
                WorkerEvent::Log(line) => self.push_log(line),
                WorkerEvent::Finished(outcome) => {
                    match outcome {
                        Ok(result) => {
                            self.push_log(format!("Finished: {}", result.summary_line()));
                            self.flash_temp("Compare complete");
                            self.job_state = JobState::Done;
                            self.selected_result_row = 0;
                            self.result = Some(result);
                        }
                        Err(err) => {
                            self.push_log(format!("FAILED: {}", err));
                            self.flash_temp("Compare failed");
                            self.job_state = JobState::Failed;
                        }
                    }
                    self.event_rx = None;
                }
            }
        }
    }

    pub fn status_text(&self) -> String {
        let state = match self.job_state {
            JobState::Idle => "Idle",
            JobState::Running => "Running",
            JobState::Done => "Done",
            JobState::Failed => "Failed",
        };
        format!(
            "State: {}  | Mode: {}  | Algo: {}",
            state,
            self.mode.label(),
            self.algorithm.label()
        )
    }

    pub fn summary_to_clipboard_text(&self) -> Option<String> {
        let result = self.result.as_ref()?;
        let mut text = String::new();
        text.push_str("HashForge Comparison\n");
        text.push_str(&format!("Mode: {}\n", result.mode.label()));
        text.push_str(&format!("Algorithm: {}\n", result.algorithm.label()));
        text.push_str(&format!("Left: {}\n", result.left.display()));
        text.push_str(&format!("Right: {}\n", result.right.display()));
        text.push_str(&format!("{}\n", result.summary_line()));

        for item in result.items.iter().take(20) {
            let icon = match item.status {
                ItemStatus::Match => "MATCH",
                ItemStatus::Different => "DIFF",
                ItemStatus::MissingLeft => "MISSING-LEFT",
                ItemStatus::MissingRight => "MISSING-RIGHT",
                ItemStatus::Error => "ERROR",
            };
            text.push_str(&format!("- [{}] {}\n", icon, item.relative_path));
        }
        Some(text)
    }

    pub fn export_report(&mut self) {
        let Some(result) = &self.result else {
            self.push_log("Nothing to export yet.");
            self.flash_temp("No result");
            return;
        };

        let out_dir = dirs::download_dir()
            .or_else(dirs::desktop_dir)
            .unwrap_or_else(|| PathBuf::from("."));

        let filename = format!(
            "hashforge-report-{}.json",
            Local::now().format("%Y%m%d-%H%M%S")
        );
        let out = out_dir.join(filename);

        match report::write_report(&out, result) {
            Ok(()) => {
                self.push_log(format!("Report exported: {}", out.display()));
                self.flash_temp("Exported JSON report");
            }
            Err(e) => {
                self.push_log(format!("Export failed: {}", e));
                self.flash_temp("Export failed");
            }
        }
    }

    pub fn flash_temp(&mut self, msg: &str) {
        self.flash = Some(msg.to_string());
        self.flash_until = self.tick + 90;
    }
}
