#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod battery;
mod cleaner;
mod i18n;
mod monitoring;
mod platform;
mod taskbar;
mod speedtest;
mod startup;
mod titlebar;
mod updater;

use std::{thread, time::Duration};
use monitoring::HardwareMonitor;
use sysinfo::System;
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
// Keep worker-thread data plain and Send. Slint models are created only
// on the UI thread because ModelRc is not Send.
fn startup_entries_data() -> Vec<(String, String, bool)> {
    startup::list()
        .into_iter()
        .map(|entry| (entry.name, entry.scope, entry.enabled))
        .collect()
}

fn startup_model(entries: Vec<(String, String, bool)>) -> slint::ModelRc<StartupEntry> {
    let rows = entries
        .into_iter()
        .map(|(name, scope, enabled)| StartupEntry {
            name: name.into(),
            scope: scope.into(),
            enabled,
        })
        .collect::<Vec<_>>();
    slint::ModelRc::new(slint::VecModel::from(rows))
}

fn battery_summary(language: &str) -> String {
    let devices = battery::discover();
    if devices.is_empty() {
        return if language == "Arabic" {
            "لم يتم اكتشاف أجهزة لاسلكية مدعومة. يعتمد دعم البطارية على بروتوكول الجهاز ونوع الاتصال.".into()
        } else {
            "No supported wireless battery devices detected. Device support depends on the device protocol and connection type.".into()
        };
    }
    devices.into_iter().map(|d| {
        let charge = d.percent.map(|p| format!("{p}%")).unwrap_or_else(|| if language == "Arabic" { "مستوى البطارية غير متاح".into() } else { "Battery level unavailable".into() });
        let state = if d.charging { if language == "Arabic" { " · جارٍ الشحن" } else { " · Charging" } } else { "" };
        format!("{} ({}) — {}{} [{}]", d.name, d.kind, charge, state, d.connection)
    }).collect::<Vec<_>>().join("\n")
}

fn settings_path() -> std::path::PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = base.join("ICC");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("settings.ini")
}

fn load_settings() -> (bool, String) {
    let content = std::fs::read_to_string(settings_path()).unwrap_or_default();
    let mut dark = true;
    let mut language = "English".to_string();
    for line in content.lines() {
        if let Some(value) = line.strip_prefix("dark=") {
            dark = value.trim() != "false";
        } else if let Some(value) = line.strip_prefix("language=") {
            if value.trim() == "Arabic" { language = "Arabic".to_string(); }
        }
    }
    (dark, language)
}

fn save_settings(dark: bool, language: &str) {
    let content = format!("dark={}\nlanguage={}\n", dark, language);
    let _ = std::fs::write(settings_path(), content);
}

fn run_powershell(query: &str) -> String {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        if let Ok(output) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", query])
            .creation_flags(CREATE_NO_WINDOW).output() {
            let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !value.is_empty() { return value; }
        }
    }
    "Unavailable".to_string()
}

fn hardware_specs(language: &str) -> String {
    let mut system = System::new_all();
    system.refresh_memory();
    let cpu_name = system.cpus().first()
        .map(|c| c.brand().trim()).filter(|s| !s.is_empty()).unwrap_or("Unknown CPU");
    let ram_total = format_bytes(Some(system.total_memory()));
    // Prefer a physical PCI graphics adapter; virtual display drivers (e.g. Parsec)
    // must not hide the actual NVIDIA/AMD/Intel GPU.
    let gpu_name = run_powershell(r#"$g = Get-CimInstance Win32_VideoController | Where-Object { $_.Name -notmatch 'Parsec|Virtual|Indirect Display|Remote Display|Basic Display' -and $_.PNPDeviceID -match '^PCI\\' }; $g = $g | Sort-Object @{Expression={ if ($_.Name -match 'NVIDIA') {0} elseif ($_.Name -match 'AMD|Radeon') {1} elseif ($_.Name -match 'Intel') {2} else {3} }}; if ($g) { $g[0].Name } else { (Get-CimInstance Win32_VideoController | Where-Object { $_.Name -notmatch 'Parsec|Virtual|Indirect Display|Remote Display' } | Select-Object -First 1 -ExpandProperty Name) }"#);
    let nvme = run_powershell("$d = Get-PhysicalDisk | Where-Object { $_.BusType -eq 'NVMe' -and $_.MediaType -eq 'SSD' } | Select-Object -First 1; if ($d) { '{0} ({1:N0} GB)' -f $d.FriendlyName, ($d.Size / 1GB) }");
    let nvme = if nvme == "Unavailable" || nvme.is_empty() {
        if language == "Arabic" { "لم يتم العثور على قرص NVMe".to_string() } else { "No NVMe SSD detected".to_string() }
    } else { nvme };
    if language == "Arabic" {
        format!("المعالج\n{cpu_name}\n\nكرت الشاشة\n{gpu_name}\n\nالذاكرة RAM\n{ram_total}\n\nSSD M.2 / NVMe\n{nvme}")
    } else {
        format!("PROCESSOR\n{cpu_name}\n\nGRAPHICS CARD\n{gpu_name}\n\nRAM\n{ram_total}\n\nM.2 SSD / NVMe\n{nvme}")
    }
}

fn main() -> Result<(), slint::PlatformError> {
    // If ICC is already running (possibly hidden in the notification area),
    // restore that instance instead of creating a second window/process.
    if !titlebar::ensure_single_instance() { return Ok(()); }
    let ui = MainWindow::new()?;

    // Connect the Slint title-bar callbacks to the native Windows window helpers.
    ui.on_begin_window_drag(|| titlebar::drag());
    ui.on_minimize_window(|| titlebar::minimize());
    ui.on_toggle_maximize_window(|| titlebar::toggle_maximize());
    ui.on_close_window(|| titlebar::close());

    ui.set_launch_at_login(startup::launch_at_login_enabled());
    ui.on_launch_at_login_changed({
        let weak = ui.as_weak();
        move |enabled| {
            let result = startup::set_launch_at_login(enabled);
            if let Some(ui) = weak.upgrade() {
                match result {
                    Ok(()) => ui.set_launch_at_login(enabled),
                    Err(error) => {
                        ui.set_startup_status(error.into());
                        ui.set_launch_at_login(startup::launch_at_login_enabled());
                    }
                }
            }
        }
    });

    let (saved_dark_mode, saved_language) = load_settings();
    ui.set_dark_mode(saved_dark_mode);
    ui.set_language(saved_language.into());
    ui.set_current_version(env!("CARGO_PKG_VERSION").into());
    ui.set_update_status(if ui.get_language().to_string() == "Arabic" { "لم يتم فحص التحديثات بعد.".into() } else { "Updates have not been checked yet.".into() });

    // Manual update check. Network work runs off the UI thread.
    ui.on_check_updates({
        let weak = ui.as_weak();
        move || {
            let Some(current) = weak.upgrade() else { return; };
            let arabic = current.get_language().to_string() == "Arabic";
            current.set_update_status(if arabic { "جارٍ التحقق من وجود تحديثات...".into() } else { "Checking for updates...".into() });
            current.set_update_available(false);
            let weak = weak.clone();
            let _ = thread::Builder::new().name("icc-update-check".into()).spawn(move || {
                let result = updater::check_latest();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        match result {
                            Ok(Some(release)) => {
                                let notes = if release.notes.trim().is_empty() { String::new() } else { format!("\n\n{}", release.notes.trim()) };
                                ui.set_update_version(format!("v{}", release.version).into());
                                ui.set_update_notes(notes.into());
                                ui.set_update_url(release.download_url.into());
                                ui.set_update_available(true);
                                ui.set_update_status(if ui.get_language().to_string() == "Arabic" { format!("يتوفر تحديث جديد: v{}", release.version).into() } else { format!("Update available: v{}", release.version).into() });
                            }
                            Ok(None) => ui.set_update_status(if ui.get_language().to_string() == "Arabic" {
                                "أنت تستخدم آخر تحديث رسمي للبرنامج.".into()
                            } else {
                                "You are using the latest official version of the app.".into()
                            }),
                            Err(error) if error == "NO_OFFICIAL_RELEASE" => ui.set_update_status(if ui.get_language().to_string() == "Arabic" {
                                "أنت تستخدم آخر تحديث رسمي للبرنامج.".into()
                            } else {
                                "You are using the latest official version of the app.".into()
                            }),
                            Err(error) => ui.set_update_status(if ui.get_language().to_string() == "Arabic" { format!("تعذر التحقق: {error}").into() } else { format!("Update check failed: {error}").into() }),
                        }
                    }
                });
            });
        }
    });

    ui.on_install_update({
        let weak = ui.as_weak();
        move || {
            let Some(current) = weak.upgrade() else { return; };
            let url = current.get_update_url().to_string();
            if url.is_empty() { return; }
            current.set_update_status(if current.get_language().to_string() == "Arabic" { "جارٍ تنزيل التحديث وتجهيزه...".into() } else { "Downloading and preparing update...".into() });
            let weak = weak.clone();
            let _ = thread::Builder::new().name("icc-update-download".into()).spawn(move || {
                let result = updater::download_and_prepare(&url);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        match result {
                            Ok(staged) => {
                                ui.set_update_status(if ui.get_language().to_string() == "Arabic" { "تم تنزيل التحديث. جارٍ إعادة تشغيل ICC...".into() } else { "Update downloaded. Restarting ICC...".into() });
                                let _ = updater::launch_installer(&staged);
                            }
                            Err(error) => ui.set_update_status(if ui.get_language().to_string() == "Arabic" { format!("فشل التحديث: {error}").into() } else { format!("Update failed: {error}").into() }),
                        }
                    }
                });
            });
        }
    });

    let weak = ui.as_weak();
    ui.on_navigate(move |page| {
        if let Some(ui) = weak.upgrade() {
            if page == "Refresh Devices" {
                ui.set_devices_info(if ui.get_language().to_string() == "Arabic" {
                    "جارٍ فحص الأجهزة في الخلفية...".into()
                } else { "Refreshing devices in the background...".into() });
                ui.set_current_page("Devices".into());
                let weak = ui.as_weak();
                let _ = thread::Builder::new().name("icc-device-refresh".into()).spawn(move || {
                    let language = weak.upgrade().map(|w| w.get_language().to_string()).unwrap_or_else(|| "English".into());
                    let info = battery_summary(&language);
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak.upgrade() { ui.set_devices_info(info.into()); }
                    });
                });
            } else {
                ui.set_current_page(page);
            }
        }
    });

    let weak = ui.as_weak();
    ui.on_theme_changed(move |dark| {
        if let Some(ui) = weak.upgrade() {
            ui.set_dark_mode(dark);
            save_settings(dark, &ui.get_language().to_string());
        }
    });
    let weak = ui.as_weak();
    ui.on_language_changed(move |language| {
        if let Some(ui) = weak.upgrade() {
            ui.set_language(language.clone());
            let selected_language = language.to_string();
            let weak = ui.as_weak();
            // Hardware discovery invokes PowerShell/CIM and must never block Slint's UI thread.
            let _ = thread::Builder::new().name("icc-hardware-language-refresh".into()).spawn(move || {
                let info = hardware_specs(&selected_language);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_hardware_info(info.into());
                    }
                });
            });
            save_settings(ui.get_dark_mode(), &ui.get_language().to_string());
        }
    });
    ui.on_scan_cleaner({
        let weak = ui.as_weak();
        move || {
            let Some(current) = weak.upgrade() else { return; };
            let selection = cleaner::CleanerSelection {
                user_temp: current.get_cleaner_temp_selected(),
                shader_cache: current.get_cleaner_shader_selected(),
                crash_dumps: current.get_cleaner_dumps_selected(),
            };
            current.set_cleaner_info(if current.get_language().to_string() == "Arabic" {
                "جارٍ فحص الملفات في الخلفية...".into()
            } else { "Scanning in the background...".into() });
            current.set_cleaner_ready(false);
            let weak = weak.clone();
            let _ = thread::Builder::new().name("icc-cleaner-scan".into()).spawn(move || {
                let report = cleaner::scan_selected(selection);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_cleaner_ready(true);
                        let msg = if ui.get_language().to_string() == "Arabic" {
                            format!("اكتمل الفحص: {} ملف · {} قابلة للتنظيف · {} تم تجاوزها أو تعذّر فحصها.", report.files, cleaner::format_bytes(report.bytes), report.errors)
                        } else {
                            format!("Scan complete: {} files · {} recoverable · {} skipped/errors.", report.files, cleaner::format_bytes(report.bytes), report.errors)
                        };
                        ui.set_cleaner_info(msg.into());
                    }
                });
            });
        }
    });
    ui.on_run_cleaner({
        let weak = ui.as_weak();
        move || {
            let Some(current) = weak.upgrade() else { return; };
            let selection = cleaner::CleanerSelection {
                user_temp: current.get_cleaner_temp_selected(),
                shader_cache: current.get_cleaner_shader_selected(),
                crash_dumps: current.get_cleaner_dumps_selected(),
            };
            current.set_cleaner_info(if current.get_language().to_string() == "Arabic" {
                "جارٍ التنظيف في الخلفية...".into()
            } else { "Cleaning in the background...".into() });
            current.set_cleaner_ready(false);
            let weak = weak.clone();
            let _ = thread::Builder::new().name("icc-cleaner-run".into()).spawn(move || {
                let report = cleaner::clean_selected(selection);
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        let msg = if ui.get_language().to_string() == "Arabic" {
                            format!("اكتمل التنظيف: تم حذف {} ملف · {} أخطاء. تم تجاوز الملفات المقفلة.", report.deleted, report.errors)
                        } else {
                            format!("Cleanup complete: {} files deleted · {} errors. Locked files were skipped.", report.deleted, report.errors)
                        };
                        ui.set_cleaner_ready(false);
                        ui.set_cleaner_info(msg.into());
                    }
                });
            });
        }
    });
    ui.on_refresh_startup({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.set_startup_status(if ui.get_language().to_string() == "Arabic" { "جارٍ تحديث القائمة...".into() } else { "Refreshing startup entries...".into() });
            }
            let weak = weak.clone();
            let _ = thread::Builder::new().name("icc-startup-refresh".into()).spawn(move || {
                let entries = startup_entries_data();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_startup_entries(startup_model(entries));
                        ui.set_startup_status(if ui.get_language().to_string() == "Arabic" { "تم تحديث القائمة.".into() } else { "Startup list updated.".into() });
                    }
                });
            });
        }
    });
    ui.on_set_startup_enabled({
        let weak = ui.as_weak();
        move |name, scope, enabled| {
            let weak = weak.clone();
            let _ = thread::Builder::new().name("icc-startup-update".into()).spawn(move || {
                let result = startup::set_enabled(&name, &scope, enabled);
                let entries = startup_entries_data();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_startup_entries(startup_model(entries));
                        let message = match result {
                            Ok(value) => value,
                            Err(error) => error,
                        };
                        ui.set_startup_status(message.into());
                    }
                });
            });
        }
    });
    ui.on_start_speed_test({
        let weak = ui.as_weak();
        move || {
            let Some(current) = weak.upgrade() else { return; };
            if current.get_speed_test_running() { return; }
            current.set_speed_test_running(true);
            current.set_speed_test_progress(0.0);
            current.set_speed_test_live_rate("—".into());
            current.set_speed_test_status(if current.get_language().to_string() == "Arabic" {
                "جارٍ البحث عن أقرب خادم وقياس زمن الاستجابة...".into()
            } else { "Finding nearby servers and measuring latency...".into() });
            current.set_speed_test_server("—".into());
            current.set_speed_test_download("—".into());
            current.set_speed_test_upload("—".into());
            current.set_speed_test_ping("—".into());
            current.set_speed_test_jitter("—".into());
            current.set_speed_test_loss("—".into());
            let weak = weak.clone();
            let _ = thread::Builder::new().name("icc-speed-test".into()).spawn(move || {
                let _ = slint::invoke_from_event_loop({
                    let weak = weak.clone();
                    move || if let Some(ui) = weak.upgrade() {
                        ui.set_speed_test_status(if ui.get_language().to_string() == "Arabic" { "جارٍ تشغيل محرك Ookla واختيار أقرب خادم...".into() } else { "Running Ookla and selecting the best server...".into() });
                        ui.set_speed_test_live_rate(if ui.get_language().to_string() == "Arabic" { "قد يستغرق الاختبار عدة ثوانٍ".into() } else { "This may take a few seconds".into() });
                    }
                });
                let outcome = speedtest::run_test();
                let _ = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.set_speed_test_running(false);
                        match outcome {
                            Ok(result) => {
                                ui.set_speed_test_server(result.server_name.into());
                                ui.set_speed_test_download(format!("{:.1}", result.download_mbps).into());
                                ui.set_speed_test_upload(format!("{:.1}", result.upload_mbps).into());
                                ui.set_speed_test_ping(format!("{:.1}", result.ping_ms).into());
                                ui.set_speed_test_jitter(format!("{:.1}", result.jitter_ms).into());
                                ui.set_speed_test_loss(format!("{:.0}%", result.packet_loss_percent).into());
                                ui.set_speed_test_progress(1.0);
                                ui.set_speed_test_live_rate(if ui.get_language().to_string() == "Arabic" { "اكتمل الاختبار".into() } else { "Test completed".into() });
                                ui.set_speed_test_status(if ui.get_language().to_string() == "Arabic" { "اكتمل اختبار السرعة عبر Ookla.".into() } else { "Ookla speed test completed.".into() });
                            }
                            Err(error) => {
                                ui.set_speed_test_live_rate("—".into());
                                ui.set_speed_test_progress(0.0);
                                ui.set_speed_test_status(if ui.get_language().to_string() == "Arabic" { format!("تعذّر إكمال الاختبار: {error}").into() } else { format!("Test failed: {error}").into() });
                            }
                        }
                    }
                });
            });
        }
    });

    ui.set_devices_info(battery_summary(&ui.get_language().to_string()).into());
    {
        let weak = ui.as_weak();
        let _ = thread::Builder::new().name("icc-startup-initial-load".into()).spawn(move || {
            let entries = startup_entries_data();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_startup_entries(startup_model(entries));
                    ui.set_startup_status(if ui.get_language().to_string() == "Arabic" { "تم تحميل قائمة بدء التشغيل.".into() } else { "Startup entries loaded.".into() });
                }
            });
        });
    }
    {
        let weak = ui.as_weak();
        let initial_language = ui.get_language().to_string();
        let _ = thread::Builder::new().name("icc-hardware-discovery".into()).spawn(move || {
            let info = hardware_specs(&initial_language);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() { ui.set_hardware_info(info.into()); }
            });
        });
    }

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
            let temp_detail: String = if s.gpu_temperature_c.is_some() { "GPU temperature".to_string() } else { "GPU temperature sensor unavailable".to_string() };
            let weak = monitor_ui.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    ui.set_cpu_level(s.cpu_percent.unwrap_or(0.0).clamp(0.0, 100.0) / 100.0);
                    ui.set_memory_level(match (s.memory_used_bytes, s.memory_total_bytes) {
                        (Some(used), Some(total)) if total > 0 => (used as f32 / total as f32).clamp(0.0, 1.0),
                        _ => 0.0,
                    });
                    ui.set_cpu_value(cpu.clone().into());
                    ui.set_cpu_detail(if ui.get_language().to_string() == "Arabic" { "استخدام المعالج مباشرة".into() } else { "Live CPU usage".into() });
                    ui.set_memory_value(mem.clone().into());
                    ui.set_memory_detail(if ui.get_language().to_string() == "Arabic" {
                        mem_detail.replace(" used / ", " مستخدم / ").replace(" total", " الإجمالي").into()
                    } else { mem_detail.clone().into() });
                    ui.set_gpu_value(gpu.clone().into());
                    ui.set_gpu_detail(if ui.get_language().to_string() == "Arabic" {
                        if s.gpu_provider_available { "تم اكتشاف مزود GPU؛ بعض القياسات غير متاحة".into() } else { "لم يتم اكتشاف مزود قياس مدعوم لكرت الشاشة".into() }
                    } else { gpu_detail.clone().into() });
                    ui.set_gpu_temp_value(temp.clone().into());
                    ui.set_gpu_temp_detail(if ui.get_language().to_string() == "Arabic" {
                        if s.gpu_temperature_c.is_some() { "درجة حرارة معالج الرسوميات".into() } else { "مستشعر حرارة GPU غير متاح".into() }
                    } else { temp_detail.clone().into() });
                }
            });
            thread::sleep(Duration::from_millis(2500));
        }
    }).expect("failed to start hardware monitoring thread");

    titlebar::install();
    ui.run()
}
