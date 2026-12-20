#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub scope: String,
    pub enabled: bool,
}

#[cfg(windows)]
mod imp {
    use super::Entry;
    use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE}, RegKey};

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

    fn open(root: winreg::HKEY, path: &str, access: u32) -> Option<RegKey> {
        RegKey::predef(root).open_subkey_with_flags(path, access).ok()
    }

    // Windows stores the actual enabled/disabled state separately from Run.
    // StartupApproved binary values commonly use 0x02 for enabled and 0x03 for disabled.
    fn approval_state(root: winreg::HKEY, name: &str) -> Option<bool> {
        let key = open(root, APPROVED, KEY_READ)?;
        let value = key.get_raw_value(name).ok()?;
        value.bytes.first().map(|b| *b != 0x03)
    }

    pub fn list() -> Vec<Entry> {
        let mut rows = Vec::new();
        for (scope, hive) in [("Current user", HKEY_CURRENT_USER), ("All users", HKEY_LOCAL_MACHINE)] {
            if let Some(run) = open(hive, RUN, KEY_READ) {
                for (name, _) in run.enum_values().flatten() {
                    // If Windows has no approval record, the Run value is normally enabled.
                    let enabled = approval_state(hive, &name).unwrap_or(true);
                    rows.push(Entry { name, scope: scope.to_string(), enabled });
                }
            }
        }
        rows.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        rows
    }

    pub fn set_enabled(target: &str, selected_scope: &str, enabled: bool) -> Result<String, String> {
        let hive = match selected_scope {
            "Current user" => HKEY_CURRENT_USER,
            "All users" => HKEY_LOCAL_MACHINE,
            _ => return Err("Unknown startup scope.".into()),
        };
        let run = open(hive, RUN, KEY_READ).ok_or_else(|| "Startup registry key is unavailable.".to_string())?;
        if run.get_raw_value(target).is_err() {
            return Err("Startup entry was not found. Windows-managed startup entries cannot be changed here yet.".into());
        }
        drop(run);
        let approved = RegKey::predef(hive).create_subkey_with_flags(APPROVED, KEY_READ | KEY_WRITE)
            .map_err(|e| format!("Cannot update Windows startup approval state: {e}"))?.0;
        let mut bytes = approved.get_raw_value(target).map(|v| v.bytes).unwrap_or_else(|_| vec![0; 12]);
        if bytes.len() < 12 { bytes.resize(12, 0); }
        bytes[0] = if enabled { 0x02 } else { 0x03 };
        let value = winreg::RegValue { bytes, vtype: winreg::enums::REG_BINARY };
        approved.set_raw_value(target, &value).map_err(|e| format!("Windows rejected the startup change: {e}"))?;
        Ok(format!("{target}: {} ({selected_scope}). Restart Windows or sign out/in for the change to take effect.", if enabled { "enabled" } else { "disabled" }))
    }

    pub fn set_launch_at_login(enabled: bool) -> Result<(), String> {
        let key = RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey_with_flags(RUN, KEY_READ | KEY_WRITE).map_err(|e| e.to_string())?.0;
        let name = "ICC";
        if enabled {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let command = format!("\"{}\"", exe.display());
            key.set_value(name, &command).map_err(|e| e.to_string())
        } else {
            match key.delete_value(name) { Ok(()) => Ok(()), Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()), Err(e) => Err(e.to_string()) }
        }
    }

    pub fn launch_at_login_enabled() -> bool {
        let Some(key) = open(HKEY_CURRENT_USER, RUN, KEY_READ) else { return false; };
        key.get_value::<String, _>("ICC").is_ok()
    }
}

#[cfg(windows)]
pub use imp::{list, set_enabled, set_launch_at_login, launch_at_login_enabled};

#[cfg(not(windows))]
pub fn list() -> Vec<Entry> { Vec::new() }
#[cfg(not(windows))]
pub fn set_enabled(_: &str, _: &str, _: bool) -> Result<String, String> { Err("Windows only.".into()) }
#[cfg(not(windows))]
pub fn set_launch_at_login(_: bool) -> Result<(), String> { Err("Windows only.".into()) }
#[cfg(not(windows))]
pub fn launch_at_login_enabled() -> bool { false }
