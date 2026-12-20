//! Taskbar and notification-area configuration.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetPosition {
    Left,
    NextToIcons,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetMode {
    Compact,
    Expanded,
    Both,
}

#[derive(Clone, Copy, Debug)]
pub struct TaskbarConfig {
    pub position: WidgetPosition,
    pub mode: WidgetMode,
    pub show_cpu: bool,
    pub show_memory: bool,
    pub show_gpu: bool,
    pub show_device_batteries: bool,
}

impl Default for TaskbarConfig {
    fn default() -> Self {
        Self {
            position: WidgetPosition::NextToIcons,
            mode: WidgetMode::Both,
            show_cpu: true,
            show_memory: true,
            show_gpu: true,
            show_device_batteries: true,
        }
    }
}
