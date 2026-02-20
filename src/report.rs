use crate::types::CompareResult;
use anyhow::Result;
use chrono::Local;
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
struct ReportDoc<'a> {
    tool: &'static str,
    generated_at: String,
    result: &'a CompareResult,
}

pub fn write_report(path: &Path, result: &CompareResult) -> Result<()> {
    let doc = ReportDoc {
        tool: "HashForge-TUI",
        generated_at: Local::now().to_rfc3339(),
        result,
    };

    let json = serde_json::to_string_pretty(&doc)?;
    fs::write(path, json)?;
    Ok(())
}
