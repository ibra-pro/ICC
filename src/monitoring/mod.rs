//! Resource monitoring contracts; concrete Windows providers are added incrementally.

#[derive(Clone, Copy, Debug)]
pub struct MonitorConfig {
    pub foreground_interval_ms: u64,
    pub background_interval_ms: u64,
    pub gaming_interval_ms: u64,
}

impl Default for MonitorConfig {
    fn default() -> Self {
        Self {
            foreground_interval_ms: 3_000,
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
}

pub trait HardwareProvider: Send {
    fn sample(&mut self) -> HardwareSnapshot;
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
}
