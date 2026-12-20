//! Lightweight hardware monitoring.
//!
//! CPU and memory readings use sysinfo. NVIDIA GPU telemetry is read from
//! the vendor-provided `nvidia-smi` utility when it is installed with the driver.
//! Missing GPU telemetry is reported as unavailable; ICC never fabricates values.

use std::process::Command;
use sysinfo::System;

#[derive(Clone, Copy, Debug)]
pub struct MonitorConfig {
    pub foreground_interval_ms: u64,
    pub background_interval_ms: u64,
    pub gaming_interval_ms: u64,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            foreground_interval_ms: 2_500,
            background_interval_ms: 15_000,
            gaming_interval_ms: 10_000,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HardwareSnapshot {
    pub cpu_percent: Option<f32>,
    pub memory_used_bytes: Option<u64>,
    pub memory_total_bytes: Option<u64>,
    pub gpu_percent: Option<f32>,
    pub gpu_memory_used_bytes: Option<u64>,
    pub gpu_memory_total_bytes: Option<u64>,
    pub cpu_temperature_c: Option<f32>,
    pub gpu_temperature_c: Option<f32>,
    pub upload_bytes_per_sec: Option<u64>,
    pub download_bytes_per_sec: Option<u64>,
    pub gpu_provider_available: bool,
}

/// Platform provider used by the UI polling worker.
pub struct HardwareMonitor {
    system: System,
}

impl HardwareMonitor {
    pub fn new() -> Self {
        let mut system = System::new();
        system.refresh_memory();
        system.refresh_cpu_usage();
        Self { system }
    }

    pub fn sample(&mut self) -> HardwareSnapshot {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();

        let mut snapshot = HardwareSnapshot {
            cpu_percent: Some(self.system.global_cpu_usage().clamp(0.0, 100.0)),
            memory_used_bytes: Some(self.system.used_memory()),
            memory_total_bytes: Some(self.system.total_memory()),
            ..HardwareSnapshot::default()
        };

        #[cfg(windows)]
        {
            if let Some(gpu) = read_nvidia_smi() {
                snapshot.gpu_percent = gpu.utilization;
                snapshot.gpu_memory_used_bytes = gpu.memory_used_bytes;
                snapshot.gpu_memory_total_bytes = gpu.memory_total_bytes;
                snapshot.gpu_temperature_c = gpu.temperature_c;
                snapshot.gpu_provider_available = true;
            }
        }

        snapshot
    }
}

impl Default for HardwareMonitor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(windows)]
#[derive(Debug)]
struct NvidiaSample {
    utilization: Option<f32>,
    memory_used_bytes: Option<u64>,
    memory_total_bytes: Option<u64>,
    temperature_c: Option<f32>,
}

#[cfg(windows)]
fn read_nvidia_smi() -> Option<NvidiaSample> {
    const QUERY: &str = "--query-gpu=utilization.gpu,memory.used,memory.total,temperature.gpu";
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x08000000;

    let output = Command::new("nvidia-smi")
        .args([QUERY, "--format=csv,noheader,nounits"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .or_else(|_| {
            Command::new(
                r"C:\Program Files\NVIDIA Corporation\NVSMI\nvidia-smi.exe",
            )
            .args([QUERY, "--format=csv,noheader,nounits"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        })
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let line = String::from_utf8_lossy(&output.stdout)
        .lines()
        .next()?
        .trim()
        .to_owned();

    let fields: Vec<&str> = line.split(',').map(str::trim).collect();
    if fields.len() < 4 {
        return None;
    }

    let parse_number = |value: &str| -> Option<f32> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("[not supported]")
            || value.eq_ignore_ascii_case("n/a")
        {
            None
        } else {
            value.parse::<f32>().ok()
        }
    };

    let mib_to_bytes = |value: Option<f32>| {
        value.map(|mib| (mib.max(0.0) * 1024.0 * 1024.0) as u64)
    };

    Some(NvidiaSample {
        utilization: parse_number(fields[0]).map(|v| v.clamp(0.0, 100.0)),
        memory_used_bytes: mib_to_bytes(parse_number(fields[1])),
        memory_total_bytes: mib_to_bytes(parse_number(fields[2])),
        temperature_c: parse_number(fields[3]),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn background_sampling_is_slower_than_foreground() {
        let cfg = MonitorConfig::default();
        assert!(cfg.background_interval_ms > cfg.foreground_interval_ms);
        assert!(cfg.gaming_interval_ms >= cfg.foreground_interval_ms);
    }

    #[test]
    fn monitor_returns_memory_snapshot() {
        let mut monitor = HardwareMonitor::new();
        let sample = monitor.sample();
        assert!(sample.memory_total_bytes.unwrap_or_default() > 0);
        assert!(sample.memory_used_bytes.is_some());
    }
}
