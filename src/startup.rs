#[cfg(windows)]
mod imp {
    use winreg::{enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE}, RegKey};

    const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
    const DISABLED: &str = "__ICC_DISABLED__";

    fn key(root: winreg::HKEY, access: u32) -> Option<RegKey> {
        RegKey::predef(root).open_subkey_with_flags(RUN, access).ok()
    }

    pub fn list() -> String {
        let mut rows = Vec::new();
        for (scope, hive) in [("Current user", HKEY_CURRENT_USER), ("All users", HKEY_LOCAL_MACHINE)] {
            if let Some(k) = key(hive, KEY_READ) {
                for item in k.enum_values().flatten() {
                    let (name, _) = item;
                    let enabled = !name.starts_with(DISABLED);
                    let shown = name.strip_prefix(DISABLED).unwrap_or(&name);
                    rows.push(format!("{} | {} | {}", shown, scope, if enabled { "Enabled" } else { "Disabled" }));
                }
            }
        }
        if rows.is_empty() {
            "No Run-key startup entries were found.".to_string()
        } else {
            format!("{} startup entries found\n\n{}", rows.len(), rows.iter().enumerate()
                .map(|(index, row)| format!("{:02}. {}", index + 1, row))
                .collect::<Vec<_>>().join("\n"))
        }
    }

    pub fn set_enabled(target: &str, enabled: bool) -> Result<String, String> {
        let target = target.trim();
        if target.is_empty() { return Err("Enter the exact application name shown in the list.".into()); }
        for (scope, hive) in [("Current user", HKEY_CURRENT_USER), ("All users", HKEY_LOCAL_MACHINE)] {
            let Some(k) = key(hive, KEY_READ | KEY_WRITE) else { continue; };
            let names: Vec<String> = k.enum_values().flatten().map(|(n, _)| n).collect();
            let found = names.iter().find(|n| {
                if enabled { n.strip_prefix(DISABLED).unwrap_or(n) == target && n.starts_with(DISABLED) }
                else { n == &target && !n.starts_with(DISABLED) }
            }).cloned();
            if let Some(old_name) = found {
                let value: winreg::RegValue = k.get_raw_value(&old_name).map_err(|e| e.to_string())?;
                let new_name = if enabled { target.to_string() } else { format!("{DISABLED}{target}") };
                k.set_raw_value(&new_name, &value).map_err(|e| format!("Registry update failed: {e}"))?;
                k.delete_value(old_name).map_err(|e| format!("Could not finish registry update: {e}"))?;
                return Ok(format!("{target}: {} ({scope}).", if enabled { "enabled" } else { "disabled" }));
            }
        }
        Err("Application name not found. Use the exact name from the list; only Run registry entries are managed.".into())
    }
}
#[cfg(windows)]
pub use imp::{list, set_enabled};

#[cfg(not(windows))]
pub fn list() -> String { "Startup Manager is available on Windows only.".into() }
#[cfg(not(windows))]
pub fn set_enabled(_: &str, _: bool) -> Result<String, String> { Err("Windows only.".into()) }
