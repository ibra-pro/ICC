use crate::{i18n::Locale, monitoring::MonitorConfig, taskbar::TaskbarConfig};

#[derive(Debug)]
pub struct AppState {
    pub locale: Locale,
    pub theme: Theme,
    pub monitor: MonitorConfig,
    pub taskbar: TaskbarConfig,
    detected_batteries: usize,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            locale: Locale::English,
            theme: Theme::FollowWindows,
            monitor: MonitorConfig::default(),
            taskbar: TaskbarConfig::default(),
            detected_batteries: 0,
        }
    }
}

impl AppState {
    pub fn set_detected_batteries(&mut self, count: usize) {
        self.detected_batteries = count;
    }

    pub fn detected_batteries(&self) -> usize {
        self.detected_batteries
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme {
    Dark,
    Light,
    FollowWindows,
}
