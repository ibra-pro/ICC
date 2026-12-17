//! Conservative user-temp cleaner. Only files inside the current user's TEMP directory are eligible.
use std::{fs, path::{Path, PathBuf}};

#[derive(Clone, Debug, Default)]
pub struct CleanupReport {
    pub files: u64,
    pub bytes: u64,
    pub deleted: u64,
    pub errors: u64,
}

fn walk(path: &Path, report: &mut CleanupReport, delete: bool) {
    let Ok(entries) = fs::read_dir(path) else { report.errors += 1; return; };
    for entry in entries.flatten() {
        let p = entry.path();
        let Ok(kind) = entry.file_type() else { report.errors += 1; continue; };
        if kind.is_symlink() { continue; }
        if kind.is_dir() {
            walk(&p, report, delete);
            if delete { let _ = fs::remove_dir(&p); }
        } else if kind.is_file() {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            report.files += 1;
            report.bytes = report.bytes.saturating_add(size);
            if delete {
                if fs::remove_file(&p).is_ok() { report.deleted += 1; }
                else { report.errors += 1; }
            }
        }
    }
}

fn temp_root() -> Option<PathBuf> {
    let p = std::env::temp_dir();
    let c = p.canonicalize().ok()?;
    // Refuse suspicious roots; TEMP must be a dedicated directory, not a drive/system root.
    if c.parent().is_none() || c == Path::new(r"C:\Windows") || c == Path::new(r"C:\") { return None; }
    Some(c)
}

pub fn scan_user_temp() -> CleanupReport {
    let mut report = CleanupReport::default();
    if let Some(root) = temp_root() { walk(&root, &mut report, false); }
    else { report.errors = 1; }
    report
}

pub fn clean_user_temp() -> CleanupReport {
    let mut report = CleanupReport::default();
    if let Some(root) = temp_root() { walk(&root, &mut report, true); }
    else { report.errors = 1; }
    report
}

pub fn format_bytes(bytes: u64) -> String {
    const GIB: f64 = 1_073_741_824.0;
    const MIB: f64 = 1_048_576.0;
    if bytes as f64 >= GIB { format!("{:.2} GiB", bytes as f64 / GIB) }
    else if bytes as f64 >= MIB { format!("{:.1} MiB", bytes as f64 / MIB) }
    else { format!("{bytes} bytes") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formats_megabytes() {
        assert_eq!(format_bytes(1_048_576), "1.0 MiB");
    }
}
