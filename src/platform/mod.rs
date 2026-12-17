//! Platform-specific integration points (Windows service, notifications, sensors).

#[cfg(windows)]
pub const PLATFORM_NAME: &str = "Windows";

#[cfg(not(windows))]
pub const PLATFORM_NAME: &str = "Unsupported";
