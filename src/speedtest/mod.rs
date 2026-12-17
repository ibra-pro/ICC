//! Internet speed testing against a user-selected LibreSpeed-compatible server.
//!
//! The engine is intentionally opt-in: it performs network traffic only when the
//! user starts a test. It does not run in the background.

use reqwest::blocking::Client;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

#[derive(Clone, Debug)]
pub struct SpeedTestConfig {
    /// Base URL of a trusted LibreSpeed-compatible server, e.g. https://speed.example.com/
    pub server_name: String,
    pub base_url: String,
    pub ping_attempts: u8,
    pub download_bytes: usize,
    pub upload_bytes: usize,
    pub timeout_secs: u64,
}

impl Default for SpeedTestConfig {
    fn default() -> Self {
        Self {
            server_name: "Custom LibreSpeed server".to_owned(),
            base_url: String::new(),
            ping_attempts: 10,
            download_bytes: 10 * 1024 * 1024,
            upload_bytes: 3 * 1024 * 1024,
            timeout_secs: 30,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SpeedTestResult {
    pub server_name: String,
    pub download_mbps: f64,
    pub upload_mbps: f64,
    pub ping_ms: f64,
    pub jitter_ms: f64,
    pub packet_loss_percent: f64,
    pub successful_pings: u8,
    pub attempted_pings: u8,
    pub tested_at_unix_secs: u64,
}

#[derive(Debug)]
pub enum SpeedTestError {
    MissingServerUrl,
    InvalidServerUrl(String),
    Http(String),
    NoSuccessfulPing,
    EmptyTransfer,
}

impl std::fmt::Display for SpeedTestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingServerUrl => write!(f, "No speed-test server URL configured"),
            Self::InvalidServerUrl(message) => write!(f, "Invalid server URL: {message}"),
            Self::Http(message) => write!(f, "Network request failed: {message}"),
            Self::NoSuccessfulPing => write!(f, "The server did not respond to any latency probe"),
            Self::EmptyTransfer => write!(f, "The server returned an empty transfer"),
        }
    }
}

impl std::error::Error for SpeedTestError {}

/// Run a foreground-only speed test against a LibreSpeed-compatible endpoint.
///
/// Expected endpoints:
/// - GET /empty.php?cors=true for latency probes
/// - GET /garbage.php?ckSize=<bytes>&cors=true for download
/// - POST /empty.php?cors=true&ckSize=<bytes> for upload
///
/// A compatible server must be selected/configured by the application. ICC does not
/// silently choose an unknown third-party server or run tests in the background.
pub fn run_test(config: &SpeedTestConfig) -> Result<SpeedTestResult, SpeedTestError> {
    let base = config.base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err(SpeedTestError::MissingServerUrl);
    }
    if !(base.starts_with("https://") || base.starts_with("http://")) {
        return Err(SpeedTestError::InvalidServerUrl(
            "URL must begin with http:// or https://".to_owned(),
        ));
    }

    let client = Client::builder()
        .timeout(Duration::from_secs(config.timeout_secs.max(1)))
        .user_agent(concat!("ICC-SpeedTest/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| SpeedTestError::Http(e.to_string()))?;

    let ping_url = format!("{base}/empty.php?cors=true");
    let mut ping_samples = Vec::new();
    let attempts = config.ping_attempts.max(1);

    for _ in 0..attempts {
        let started = Instant::now();
        if let Ok(response) = client.get(&ping_url).send() {
            if response.status().is_success() {
                // Consume the small response so the request is fully completed.
                let _ = response.bytes();
                ping_samples.push(started.elapsed().as_secs_f64() * 1_000.0);
            }
        }
    }

    if ping_samples.is_empty() {
        return Err(SpeedTestError::NoSuccessfulPing);
    }

    let ping_ms = mean(&ping_samples);
    let jitter_ms = population_stddev(&ping_samples, ping_ms);
    let packet_loss_percent =
        ((attempts as usize - ping_samples.len()) as f64 / attempts as f64) * 100.0;

    let download_url = format!(
        "{base}/garbage.php?ckSize={}&cors=true",
        config.download_bytes
    );
    let download_started = Instant::now();
    let download_response = client
        .get(download_url)
        .send()
        .map_err(|e| SpeedTestError::Http(e.to_string()))?
        .error_for_status()
        .map_err(|e| SpeedTestError::Http(e.to_string()))?;
    let downloaded = download_response
        .bytes()
        .map_err(|e| SpeedTestError::Http(e.to_string()))?
        .len();
    let download_elapsed = download_started.elapsed().as_secs_f64();
    if downloaded == 0 || download_elapsed <= 0.0 {
        return Err(SpeedTestError::EmptyTransfer);
    }
    let download_mbps = mbps(downloaded, download_elapsed);

    let upload_url = format!("{base}/empty.php?cors=true&ckSize={}", config.upload_bytes);
    let payload = vec![0_u8; config.upload_bytes];
    let upload_started = Instant::now();
    let upload_response = client
        .post(upload_url)
        .body(payload)
        .send()
        .map_err(|e| SpeedTestError::Http(e.to_string()))?
        .error_for_status()
        .map_err(|e| SpeedTestError::Http(e.to_string()))?;
    let _ = upload_response
        .bytes()
        .map_err(|e| SpeedTestError::Http(e.to_string()))?;
    let upload_elapsed = upload_started.elapsed().as_secs_f64();
    if upload_elapsed <= 0.0 {
        return Err(SpeedTestError::EmptyTransfer);
    }
    let upload_mbps = mbps(config.upload_bytes, upload_elapsed);

    let tested_at_unix_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    Ok(SpeedTestResult {
        server_name: config.server_name.clone(),
        download_mbps,
        upload_mbps,
        ping_ms,
        jitter_ms,
        packet_loss_percent,
        successful_pings: ping_samples.len() as u8,
        attempted_pings: attempts,
        tested_at_unix_secs,
    })
}

fn mbps(bytes: usize, seconds: f64) -> f64 {
    (bytes as f64 * 8.0) / seconds / 1_000_000.0
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

fn population_stddev(values: &[f64], average: f64) -> f64 {
    let variance = values
        .iter()
        .map(|value| {
            let delta = value - average;
            delta * delta
        })
        .sum::<f64>()
        / values.len() as f64;
    variance.sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_transfer_rate_to_megabits_per_second() {
        assert!((mbps(1_000_000, 1.0) - 8.0).abs() < 0.0001);
    }

    #[test]
    fn calculates_average_latency() {
        assert!((mean(&[10.0, 20.0, 30.0]) - 20.0).abs() < 0.0001);
    }

    #[test]
    fn zero_variance_means_zero_jitter() {
        assert_eq!(population_stddev(&[12.0, 12.0, 12.0], 12.0), 0.0);
    }

    #[test]
    fn requires_a_configured_server() {
        let error = run_test(&SpeedTestConfig::default()).unwrap_err();
        assert!(matches!(error, SpeedTestError::MissingServerUrl));
    }
}
