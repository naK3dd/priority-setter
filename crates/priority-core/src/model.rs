use crate::{CpuPriorityClass, ExecutableName};
use serde::{Deserialize, Serialize};

/// A persisted Windows IFEO CPU priority rule.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PriorityRule {
    pub executable: ExecutableName,
    pub priority: CpuPriorityClass,
}

/// A deduplicated snapshot of a currently running Windows executable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningProcess {
    pub executable: ExecutableName,
    /// Number of live OS processes sharing this executable image name.
    pub instance_count: usize,
    /// Representative PID (lowest active PID for this image).
    pub primary_pid: u32,
}

/// Curated preset entry for games/workloads that often require paired executables
/// (such as a launcher + game binary).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PresetEntry {
    pub title: &'static str,
    pub category: &'static str,
    pub executables: &'static [&'static str],
    pub recommended: CpuPriorityClass,
    pub note: &'static str,
    pub anti_cheat_caution: bool,
}

/// Current process elevation state on Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrivilegeStatus {
    Elevated,
    StandardUser,
}

impl PrivilegeStatus {
    pub const fn is_elevated(self) -> bool {
        matches!(self, Self::Elevated)
    }
}
