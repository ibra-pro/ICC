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
    if bytes as f64 >= GIB {
        format!("{:.1} GiB", bytes as f64 / GIB)
    } else {
        format!("{:.0} MiB", bytes as f64 / MIB)
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;

    let ui_weak = ui.as_weak();
    ui.on_navigate(move |page| {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_current_page(page);
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_theme_changed(move |dark| {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_dark_mode(dark);
        }
    });

    let ui_weak = ui.as_weak();
    ui.on_language_changed(move |language| {
        if let Some(ui) = ui_weak.upgrade() {
            ui.set_language(language);
        }
    });

    ui.on_start_speed_test(|| {
        eprintln!("Speed test UI action received. Server selection and async execution are next.");
    });

    // Sampling runs off the UI thread. Updates are marshalled back to Slint's event loop.
    let monitor_ui = ui.as_weak();
    thread::Builder::new()
        .name("icc-hardware-monitor".to_owned())
        .spawn(move || {
            let mut monitor = HardwareMonitor::new();

            loop {
                let snapshot = monitor.sample();
                let cpu_value = format_percent(snapshot.cpu_percent);
                let memory_value = match (
                    snapshot.memory_used_bytes,
                    snapshot.memory_total_bytes,
                ) {
                    (Some(used), Some(total)) if total > 0 => {
                        format!("{:.0}%", used as f64 / total as f64 * 100.0)
                    }
                    _ => "—".to_owned(),
                };
                let memory_detail = match (
                    snapshot.memory_used_bytes,
                    snapshot.memory_total_bytes,
                ) {
                    (Some(used), Some(total)) => {
                        format!("{} used / {} total", format_bytes(Some(used)), format_bytes(Some(total)))
                    }
                    _ => "Memory telemetry unavailable".to_owned(),
                };
                let gpu_value = format_percent(snapshot.gpu_percent);
                let gpu_detail = if snapshot.gpu_provider_available {
                    match (
                        snapshot.gpu_memory_used_bytes,
                        snapshot.gpu_memory_total_bytes,
                    ) {
                        (Some(used), Some(total)) => format!(
                            "VRAM {} / {}",
                            format_bytes(Some(used)),
                            format_bytes(Some(total))
                        ),
                        _ => "NVIDIA telemetry available".to_owned(),
                    }
                } else {
                    "NVIDIA telemetry unavailable (nvidia-smi not found)".to_owned()
                };
                let gpu_temp_value = snapshot
                    .gpu_temperature_c
                    .map(|v| format!("{v:.0}°C"))
                    .unwrap_or_else(|| "—".to_owned());
                let gpu_temp_detail = if snapshot.gpu_temperature_c.is_some() {
                    "NVIDIA GPU temperature".to_owned()
                } else {
                    "Temperature sensor unavailable".to_owned()
                };

                let weak = monitor_ui.clone();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_cpu_value(cpu_value.into());
                        ui.set_cpu_detail("Live CPU usage".into());
                        ui.set_memory_value(memory_value.into());
                        ui.set_memory_detail(memory_detail.into());
                        ui.set_gpu_value(gpu_value.into());
                        ui.set_gpu_detail(gpu_detail.into());
                        ui.set_gpu_temp_value(gpu_temp_value.into());
                        ui.set_gpu_temp_detail(gpu_temp_detail.into());
                    }
                });

                thread::sleep(Duration::from_millis(2_500));
            }
        })
        .expect("failed to start hardware monitoring thread");

    ui.run()
}
