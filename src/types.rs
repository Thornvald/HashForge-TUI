use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CompareMode {
    Files,
    Directories,
}

impl CompareMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Files => Self::Directories,
            Self::Directories => Self::Files,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Files => "File vs File",
            Self::Directories => "Directory vs Directory",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum HashAlgorithm {
    Sha256,
    Sha1,
    Md5,
    Blake3,
}

impl HashAlgorithm {
    pub fn cycle(self) -> Self {
        match self {
            Self::Sha256 => Self::Sha1,
            Self::Sha1 => Self::Md5,
            Self::Md5 => Self::Blake3,
            Self::Blake3 => Self::Sha256,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Sha256 => "SHA-256",
            Self::Sha1 => "SHA-1",
            Self::Md5 => "MD5",
            Self::Blake3 => "BLAKE3",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPanel {
    Inputs,
    Result,
    Logs,
}

impl FocusPanel {
    pub fn next(self) -> Self {
        match self {
            Self::Inputs => Self::Result,
            Self::Result => Self::Logs,
            Self::Logs => Self::Inputs,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Inputs => Self::Logs,
            Self::Result => Self::Inputs,
            Self::Logs => Self::Result,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputField {
    Mode,
    PathA,
    PathB,
    Algorithm,
}

impl InputField {
    pub fn next(self) -> Self {
        match self {
            Self::Mode => Self::PathA,
            Self::PathA => Self::PathB,
            Self::PathB => Self::Algorithm,
            Self::Algorithm => Self::Mode,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            Self::Mode => Self::Algorithm,
            Self::PathA => Self::Mode,
            Self::PathB => Self::PathA,
            Self::Algorithm => Self::PathB,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathTarget {
    A,
    B,
}

#[derive(Debug, Clone)]
pub enum Dialog {
    Help,
    PathInput { target: PathTarget, value: String },
}

#[derive(Debug, Clone, Serialize)]
pub struct CompareItem {
    pub relative_path: String,
    pub left: Option<PathBuf>,
    pub right: Option<PathBuf>,
    pub left_hash: Option<String>,
    pub right_hash: Option<String>,
    pub status: ItemStatus,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub enum ItemStatus {
    Match,
    Different,
    MissingLeft,
    MissingRight,
    Error,
}

#[derive(Debug, Clone, Serialize)]
pub struct CompareResult {
    pub mode: CompareMode,
    pub algorithm: HashAlgorithm,
    pub left: PathBuf,
    pub right: PathBuf,
    pub items: Vec<CompareItem>,
    pub matched: usize,
    pub different: usize,
    pub missing_left: usize,
    pub missing_right: usize,
    pub errors: usize,
}

impl CompareResult {
    pub fn summary_line(&self) -> String {
        format!(
            "{} | match: {} diff: {} missing-left: {} missing-right: {} errors: {}",
            self.algorithm.label(),
            self.matched,
            self.different,
            self.missing_left,
            self.missing_right,
            self.errors,
        )
    }
}

#[derive(Debug)]
pub enum WorkerEvent {
    Log(String),
    Finished(Result<CompareResult, String>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    Idle,
    Running,
    Done,
    Failed,
}
