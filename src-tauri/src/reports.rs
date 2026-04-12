use crate::pvp::PvpMode;
use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::path::Path;
use uuid::Uuid;

pub const REPORT_EMAIL: &str = "wsong32@pupils.nlcsjeju.kr";

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorReportRequest {
    pub feature: String,
    pub message: String,
    #[serde(default)]
    pub minecraft_version: Option<String>,
    #[serde(default)]
    pub pvp_mode: Option<PvpMode>,
    #[serde(default)]
    pub preset_name: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ErrorReportResult {
    pub report_id: String,
    pub report_path: String,
    pub email: String,
    pub mailto_url: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct StoredErrorReport {
    report_id: String,
    created_at: String,
    launcher_version: String,
    feature: String,
    message: String,
    minecraft_version: Option<String>,
    pvp_mode: Option<String>,
    preset_name: Option<String>,
    operating_system: String,
    architecture: String,
}

fn percent_encode(input: &str) -> String {
    let mut encoded = String::new();

    for byte in input.bytes() {
        let is_unreserved = byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~');
        if is_unreserved {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }

    encoded
}

fn mode_label(mode: Option<PvpMode>) -> Option<String> {
    mode.map(|value| match value {
        PvpMode::Legacy => "legacy".to_string(),
        PvpMode::Modern => "modern".to_string(),
    })
}

pub fn create_error_report(data_dir: &Path, request: ErrorReportRequest) -> Result<ErrorReportResult> {
    let report_id = Uuid::new_v4().to_string();
    let reports_dir = data_dir.join("reports");
    let report_path = reports_dir.join(format!("error-report-{report_id}.json"));

    std::fs::create_dir_all(&reports_dir)
        .with_context(|| format!("Failed to create {}", reports_dir.display()))?;

    let stored = StoredErrorReport {
        report_id: report_id.clone(),
        created_at: Utc::now().to_rfc3339(),
        launcher_version: env!("CARGO_PKG_VERSION").to_string(),
        feature: request.feature.clone(),
        message: request.message.clone(),
        minecraft_version: request.minecraft_version.clone(),
        pvp_mode: mode_label(request.pvp_mode),
        preset_name: request.preset_name.clone(),
        operating_system: std::env::consts::OS.to_string(),
        architecture: std::env::consts::ARCH.to_string(),
    };

    std::fs::write(&report_path, serde_json::to_vec_pretty(&stored)?)
        .with_context(|| format!("Failed to write {}", report_path.display()))?;

    let subject = format!("Vantage error report {}", stored.report_id);
    let body = format!(
        "A Vantage error report has been created.\n\nFeature: {}\nMinecraft version: {}\nPvP mode: {}\nPreset: {}\nOS: {}\nArch: {}\nLauncher version: {}\nReport file: {}\n\nError:\n{}\n",
        stored.feature,
        stored.minecraft_version.as_deref().unwrap_or("unknown"),
        stored.pvp_mode.as_deref().unwrap_or("unknown"),
        stored.preset_name.as_deref().unwrap_or("unknown"),
        stored.operating_system,
        stored.architecture,
        stored.launcher_version,
        report_path.display(),
        stored.message
    );

    Ok(ErrorReportResult {
        report_id,
        report_path: report_path.to_string_lossy().to_string(),
        email: REPORT_EMAIL.to_string(),
        mailto_url: format!(
            "mailto:{}?subject={}&body={}",
            REPORT_EMAIL,
            percent_encode(&subject),
            percent_encode(&body)
        ),
    })
}
