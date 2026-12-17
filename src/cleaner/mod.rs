//! Safe cleanup planning. Deletion is intentionally not implemented in this bootstrap.

use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupCategory {
    UserTemp,
    WindowsTemp,
    RecycleBin,
    BrowserCache,
}

#[derive(Clone, Debug)]
pub struct CleanupTarget {
    pub category: CleanupCategory,
    pub path: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub struct CleanupPlan {
    pub targets: Vec<CleanupTarget>,
    pub estimated_bytes: u64,
    pub files_found: u64,
}

impl CleanupPlan {
    /// Build a conservative plan from the current user's TEMP directory.
    /// A later implementation will canonicalize every path and refuse system roots,
    /// reparse-point escapes, locked files, and paths outside explicit allowlists.
    pub fn user_temp() -> Option<CleanupTarget> {
        std::env::var_os("TEMP").map(|path| CleanupTarget {
            category: CleanupCategory::UserTemp,
            path: PathBuf::from(path),
        })
    }
}
