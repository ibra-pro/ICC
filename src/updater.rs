//! GitHub Releases updater for the official ICC repository.
use serde_json::Value;
use std::{fs, io::{Cursor, Read, Write}, path::{Path, PathBuf}, process::Command};

const OWNER: &str = "ibra-pro";
const REPO: &str = "ICC";
const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub download_url: String,
}

fn client() -> Result<reqwest::blocking::Client, String> {
    reqwest::blocking::Client::builder()
        .user_agent(concat!("ICC-Updater/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(45))
        .build().map_err(|e| format!("Could not initialize updater: {e}"))
}

pub fn check_latest() -> Result<Option<ReleaseInfo>, String> {
    let url = format!("https://api.github.com/repos/{OWNER}/{REPO}/releases/latest");
    let response = client()?.get(url).send().map_err(|e| format!("GitHub connection failed: {e}"))?;
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        // GitHub returns 404 until the repository has its first published release.
        // This is an expected setup state, not a network/update failure.
        return Err("NO_OFFICIAL_RELEASE".into());
    }
    let response = response.error_for_status().map_err(|e| format!("GitHub request failed: {e}"))?;
    let release: Value = response.json().map_err(|e| format!("Invalid release response: {e}"))?;
    if release.get("draft").and_then(Value::as_bool).unwrap_or(false)
        || release.get("prerelease").and_then(Value::as_bool).unwrap_or(false) {
        return Err("The latest GitHub release is not a stable release.".into());
    }
    let tag = release.get("tag_name").and_then(Value::as_str).ok_or("Release tag is missing")?;
    let version = tag.trim_start_matches('v').to_string();
    let notes = release.get("body").and_then(Value::as_str).unwrap_or("").to_string();
    let assets = release.get("assets").and_then(Value::as_array).ok_or("Release has no downloadable assets")?;
    let asset = assets.iter().find(|a| {
        let name = a.get("name").and_then(Value::as_str).unwrap_or("").to_ascii_lowercase();
        name.ends_with(".zip")
    }).ok_or("Release ZIP asset was not found")?;
    let download_url = asset.get("browser_download_url").and_then(Value::as_str).ok_or("Release download URL is missing")?.to_string();
    if compare_versions(&version, CURRENT_VERSION) <= 0 { return Ok(None); }
    Ok(Some(ReleaseInfo { version, notes, download_url }))
}

fn compare_versions(a: &str, b: &str) -> i32 {
    let parse = |s: &str| -> Vec<u64> {
        s.split('.').map(|p| p.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().unwrap_or(0)).collect()
    };
    let av = parse(a); let bv = parse(b);
    for i in 0..av.len().max(bv.len()) {
        let x = *av.get(i).unwrap_or(&0); let y = *bv.get(i).unwrap_or(&0);
        if x > y { return 1; } if x < y { return -1; }
    }
    0
}

pub fn download_and_prepare(url: &str) -> Result<PathBuf, String> {
    let response = client()?.get(url).send().map_err(|e| format!("Download failed: {e}"))?
        .error_for_status().map_err(|e| format!("Download failed: {e}"))?;
    let bytes = response.bytes().map_err(|e| format!("Could not read update package: {e}"))?;
    if bytes.len() < 1024 { return Err("The update package is unexpectedly small.".into()); }
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| format!("Invalid update ZIP: {e}"))?;
    let mut exe_data = None;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        if Path::new(file.name()).file_name().and_then(|n| n.to_str()).map(|n| n.eq_ignore_ascii_case("ICC.exe")).unwrap_or(false) {
            let mut data = Vec::new();
            file.read_to_end(&mut data).map_err(|e| format!("Could not extract ICC.exe: {e}"))?;
            if data.len() < 100_000 { return Err("The downloaded ICC.exe failed the size validation.".into()); }
            exe_data = Some(data); break;
        }
    }
    let exe_data = exe_data.ok_or("ICC.exe was not found inside the release ZIP")?;
    let temp = std::env::temp_dir().join(format!("ICC-update-{}", std::process::id()));
    fs::create_dir_all(&temp).map_err(|e| format!("Could not create update folder: {e}"))?;
    let staged = temp.join("ICC.new.exe");
    let mut out = fs::File::create(&staged).map_err(|e| format!("Could not stage update: {e}"))?;
    out.write_all(&exe_data).map_err(|e| format!("Could not write update: {e}"))?;
    Ok(staged)
}

/// Starts a short-lived PowerShell helper, then exits the current process so the
/// executable can be replaced. The helper relaunches ICC after a successful copy.
pub fn launch_installer(staged_exe: &Path) -> Result<(), String> {
    #[cfg(windows)] {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        let current_exe = std::env::current_exe().map_err(|e| format!("Cannot locate ICC.exe: {e}"))?;
        let pid = std::process::id();
        let script = staged_exe.parent().ok_or("Invalid staging path")?.join("install-update.ps1");
        let ps = format!(r#"$ErrorActionPreference = 'Stop'
$target = '{target}'
$staged = '{staged}'
$pidToWait = {pid}
try {{
  Wait-Process -Id $pidToWait -ErrorAction SilentlyContinue
  Start-Sleep -Milliseconds 700
  Copy-Item -LiteralPath $staged -Destination $target -Force
  Start-Process -FilePath $target
}} catch {{
  Add-Content -LiteralPath (Join-Path $env:TEMP 'ICC-updater-error.log') -Value $_.Exception.Message
}}"#,
            target = current_exe.to_string_lossy().replace('\'', "''"),
            staged = staged_exe.to_string_lossy().replace('\'', "''"), pid = pid);
        fs::write(&script, ps).map_err(|e| format!("Could not create installer helper: {e}"))?;
        Command::new("powershell.exe").args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&script).creation_flags(CREATE_NO_WINDOW).spawn()
            .map_err(|e| format!("Could not start update installer: {e}"))?;
        std::process::exit(0);
    }
    #[cfg(not(windows))] { let _ = staged_exe; Err("In-app updates are currently supported on Windows only.".into()) }
}
