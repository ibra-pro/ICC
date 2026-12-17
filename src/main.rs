mod app;
mod battery;
mod cleaner;
mod i18n;
mod monitoring;
mod platform;
mod taskbar;
mod speedtest;

slint::include_modules!();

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

    ui.run()
}
