//! Ookla Speedtest CLI adapter. The official CLI is packaged beside ICC by the
//! Windows build workflow; no separate user installation is required.
use serde_json::Value;
use std::{path::PathBuf, process::Command};
#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[derive(Clone, Debug, PartialEq)]
pub struct SpeedTestResult {
    pub server_name: String,
    pub download_mbps: f64,
    pub upload_mbps: f64,
    pub ping_ms: f64,
    pub jitter_ms: f64,
    pub packet_loss_percent: f64,
}

#[derive(Debug)]
pub enum SpeedTestError { CliMissing, Launch(String), Failed(String), InvalidOutput(String) }
impl std::fmt::Display for SpeedTestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CliMissing => write!(f, "Ookla Speedtest engine is missing. Re-download the complete ICC package."),
            Self::Launch(e) => write!(f, "Could not start Ookla Speedtest: {e}"),
            Self::Failed(e) => write!(f, "Ookla Speedtest failed: {e}"),
            Self::InvalidOutput(e) => write!(f, "Could not read Ookla results: {e}"),
        }
    }
}
impl std::error::Error for SpeedTestError {}

// The Ookla executable is embedded into ICC at build time. At runtime it is
// unpacked to the OS temporary directory (never beside ICC.exe), launched
// without a console window, and removed after the test completes.
#[cfg(windows)]
fn cli_path() -> Result<PathBuf, SpeedTestError> {
    static CLI: &[u8] = include_bytes!(env!("ICC_OOKLA_CLI_PATH"));
    let path = std::env::temp_dir().join(format!("icc-speedtest-{}.exe", std::process::id()));
    if !path.is_file() {
        std::fs::write(&path, CLI).map_err(|e| SpeedTestError::Launch(e.to_string()))?;
    }
    Ok(path)
}

#[cfg(not(windows))]
fn cli_path() -> Result<PathBuf, SpeedTestError> {
    Err(SpeedTestError::CliMissing)
}

/// Runs the official Ookla CLI once, with automatic best-server selection.
/// The first invocation accepts Ookla's license and GDPR notice on behalf of
/// the user through the documented command-line switches.
pub fn run_test() -> Result<SpeedTestResult, SpeedTestError> {
    let executable = cli_path()?;
    let mut command = Command::new(&executable);
    command.args(["--format=json", "--accept-license", "--accept-gdpr"]);
    #[cfg(windows)]
    command.creation_flags(0x08000000); // CREATE_NO_WINDOW
    let output = command.output().map_err(|e| SpeedTestError::Launch(e.to_string()))?;
    let _ = std::fs::remove_file(&executable);
    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(SpeedTestError::Failed(if detail.is_empty() { format!("process exited with {}", output.status) } else { detail }));
    }
    let json: Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| SpeedTestError::InvalidOutput(e.to_string()))?;
    let number = |path: &[&str]| -> Result<f64, SpeedTestError> {
        let mut v = &json;
        for key in path { v = v.get(*key).ok_or_else(|| SpeedTestError::InvalidOutput(format!("missing {}", path.join("."))))?; }
        v.as_f64().ok_or_else(|| SpeedTestError::InvalidOutput(format!("invalid {}", path.join("."))))
    };
    let string = |path: &[&str]| -> String {
        let mut v = &json;
        for key in path { let Some(next) = v.get(*key) else { return "Unknown server".into(); }; v = next; }
        v.as_str().unwrap_or("Unknown server").to_string()
    };
    // Ookla JSON bandwidth is bytes/second; convert to decimal megabits/second.
    Ok(SpeedTestResult {
        server_name: format!("{} · {}", string(&["server", "name"]), string(&["server", "location"])),
        download_mbps: number(&["download", "bandwidth"])? * 8.0 / 1_000_000.0,
        upload_mbps: number(&["upload", "bandwidth"])? * 8.0 / 1_000_000.0,
        ping_ms: number(&["ping", "latency"] )?,
        jitter_ms: number(&["ping", "jitter"] )?,
        packet_loss_percent: json.get("packetLoss").and_then(Value::as_f64).unwrap_or(0.0),
    })
}
