mod app;
mod battery;
mod cleaner;
mod i18n;
mod monitoring;
mod platform;
mod taskbar;
mod speedtest;

use std::{thread, time::Duration};
use monitoring::HardwareMonitor;
use slint::ComponentHandle;

slint::include_modules!();

fn format_percent(value: Option<f32>) -> String {
    value.map(|v| format!("{v:.0}%")).unwrap_or_else(|| "—".to_owned())
}
fn format_bytes(value: Option<u64>) -> String {
    let Some(bytes) = value else { return "—".to_owned(); };
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MIB: f64 = 1024.0 * 1024.0;
    if bytes as f64 >= GIB { format!("{:.1} GiB", bytes as f64 / GIB) }
    else if bytes as f64 >= MIB { format!("{:.0} MiB", bytes as f64 / MIB) }
    else { format!("{:.0} MiB", bytes as f64 / 1024.0 / 1024.0) }
}
fn battery_summary() -> String {
    let devices = battery::discover();
    if devices.is_empty() {
        return "No supported wireless battery devices detected. Device support depends on the device protocol and connection type.".into();
    }
    devices.into_iter().map(|d| {
        let charge = d.percent.map(|p| format!("{p}%")).unwrap_or_else(|| "Battery level unavailable".into());
        let state = if d.charging { " · Charging" } else { "" };
        format!("{} ({}) — {}{} [{}]", d.name, d.kind, charge, state, d.connection)
    }).collect::<Vec<_>>().join("\n")
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    let weak = ui.as_weak();
    ui.on_navigate(move |page| {
        if let Some(ui) = weak.upgrade() {
            if page == "Refresh Devices" {
                ui.set_devices_info(battery_summary().into());
                ui.set_current_page("Devices".into());
            } else {
                ui.set_current_page(page);
            }
        }
    });

    let weak = ui.as_weak();
    ui.on_theme_changed(move |dark| {
        if let Some(ui) = weak.upgrade() { ui.set_dark_mode(dark); }
    });
    let weak = ui.as_weak();
    ui.on_language_changed(move |language| {
        if let Some(ui) = weak.upgrade() { ui.set_language(language); }
    });
    ui.on_scan_cleaner({
        let weak = ui.as_weak();
        move || {
            let report = cleaner::scan_user_temp();
            if let Some(ui) = weak.upgrade() {
                ui.set_cleaner_ready(true);
                ui.set_cleaner_info(format!(
                    "Scan complete: {} files · {} recoverable · {} skipped/errors. Only your user TEMP folder was scanned.",
                    report.files, cleaner::format_bytes(report.bytes), report.errors
                ).into());
            }
        }
    });
    ui.on_run_cleaner({
        let weak = ui.as_weak();
        move || {
            let report = cleaner::clean_user_temp();
            if let Some(ui) = weak.upgrade() {
                ui.set_cleaner_ready(false);
                ui.set_cleaner_info(format!(
                    "Cleanup complete: {} files deleted · {} encountered errors. Locked files and links are skipped.",
                    report.deleted, report.errors
                ).into());
            }
        }
    });
    ui.on_start_speed_test(|| {
        eprintln!("Speed test is deferred in this build.");
    });

    ui.set_devices_info(battery_summary().into());

    let monitor_ui = ui.as_weak();
    thread::Builder::new().name("icc-hardware-monitor".into()).spawn(move || {
        let mut monitor = HardwareMonitor::new();
        loop {
            let s = monitor.sample();
            let cpu = format_percent(s.cpu_percent);
            let mem = match (s.memory_used_bytes, s.memory_total_bytes) {
                (Some(u), Some(t)) if t > 0 => format!("{:.0}%", u as f64 / t as f64 * 100.0),
                _ => "—".into()
            };
            let mem_detail = match (s.memory_used_bytes, s.memory_total_bytes) {
                (Some(u), Some(t)) => format!("{} used / {} total", format_bytes(Some(u)), format_bytes(Some(t))),
                _ => "Memory telemetry unavailable".into()
            };
            let gpu = format_percent(s.gpu_percent);
            let gpu_detail = if s.gpu_provider_available {
                match (s.gpu_memory_used_bytes, s.gpu_memory_total_bytes) {
                    (Some(u), Some(t)) => format!("VRAM {} / {}", format_bytes(Some(u)), format_bytes(Some(t))),
                    _ => "GPU provider detected; some metrics unavailable".into()
                }
            } else { "No supported GPU telemetry provider detected".into() };
            let temp = s.gpu_temperature_c.map(|v| format!("{v:.0}°C")).unwrap_or_else(|| "—".into());
let temp_detail: String = if s.gpu_temperature_c.is_some() {
    "GPU temperature".to_string()
} else {
    "GPU temperature sensor unavailable".to_string()
};            let hardware = format!(
                "CPU usage: {cpu}\nMemory: {mem} ({mem_detail})\nGPU usage: {gpu}\n{gpu_detail}\nGPU temperature: {temp}\n{temp_detail}"
            );
            let weak = monitor_ui.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_cpu_value(cpu.into());
                    ui.set_cpu_detail("Live CPU usage".into());
                    ui.set_memory_value(mem.into());
                    ui.set_memory_detail(mem_detail.into());
                    ui.set_gpu_value(gpu.into());
                    ui.set_gpu_detail(gpu_detail.into());
                    ui.set_gpu_temp_value(temp.into());
                    ui.set_gpu_temp_detail(temp_detail.into());
                    ui.set_hardware_info(hardware.into());
                }
            });
            thread::sleep(Duration::from_millis(2500));
        }
    }).expect("failed to start hardware monitoring thread");

    ui.run()
}
