use serde::{Deserialize, Serialize};
use std::fmt;

/// Windows IFEO `PerfOptions\CpuPriorityClass` registry DWORD values.
///
/// Reference: Windows NT Image File Execution Options (`CpuPriorityClass`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CpuPriorityClass {
    /// DWORD 1 — Windows `IDLE_PRIORITY_CLASS` (displayed as "Low" in Task Manager).
    Low,
    /// DWORD 5 — Below standard scheduling priority.
    BelowNormal,
    /// DWORD 2 — Standard Windows process scheduling priority.
    Normal,
    /// DWORD 6 — Slightly elevated scheduling priority (balanced default for games).
    AboveNormal,
    /// DWORD 3 — High scheduling priority (maximum recommended for interactive workloads).
    High,
    /// DWORD 4 — Realtime priority (can starve OS/input threads; displayed read-only).
    Realtime,
}

impl CpuPriorityClass {
    /// All five standard user-selectable priority levels, ordered highest to lowest.
    pub const SELECTABLE_LEVELS: [Self; 5] = [
        Self::High,
        Self::AboveNormal,
        Self::Normal,
        Self::BelowNormal,
        Self::Low,
    ];

    /// Converts to the exact Windows IFEO `CpuPriorityClass` `REG_DWORD` value.
    pub const fn to_dword(self) -> u32 {
        match self {
            Self::Low => 1,
            Self::Normal => 2,
            Self::High => 3,
            Self::Realtime => 4,
            Self::BelowNormal => 5,
            Self::AboveNormal => 6,
        }
    }

    /// Parses a Windows IFEO `CpuPriorityClass` `REG_DWORD` value.
    pub const fn from_dword(value: u32) -> Option<Self> {
        match value {
            1 => Some(Self::Low),
            2 => Some(Self::Normal),
            3 => Some(Self::High),
            4 => Some(Self::Realtime),
            5 => Some(Self::BelowNormal),
            6 => Some(Self::AboveNormal),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::BelowNormal => "Below Normal",
            Self::Normal => "Normal",
            Self::AboveNormal => "Above Normal",
            Self::High => "High",
            Self::Realtime => "Realtime",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::BelowNormal => "Below",
            Self::Normal => "Normal",
            Self::AboveNormal => "Above",
            Self::High => "High",
            Self::Realtime => "RT",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Low => "Runs only when CPU is otherwise idle (DWORD 1)",
            Self::BelowNormal => "Lower scheduling weight than normal apps (DWORD 5)",
            Self::Normal => "Default Windows scheduling priority (DWORD 2)",
            Self::AboveNormal => "Balanced boost without starving background tasks (DWORD 6)",
            Self::High => "Aggressive CPU scheduling for latency-sensitive games (DWORD 3)",
            Self::Realtime => "Unrestricted OS-level priority — not recommended (DWORD 4)",
        }
    }
}

impl fmt::Display for CpuPriorityClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_all_known_dwords() {
        let cases = [
            (1, CpuPriorityClass::Low),
            (2, CpuPriorityClass::Normal),
            (3, CpuPriorityClass::High),
            (4, CpuPriorityClass::Realtime),
            (5, CpuPriorityClass::BelowNormal),
            (6, CpuPriorityClass::AboveNormal),
        ];

        for (dword, level) in cases {
            assert_eq!(level.to_dword(), dword);
            assert_eq!(CpuPriorityClass::from_dword(dword), Some(level));
        }

        assert_eq!(CpuPriorityClass::from_dword(0), None);
        assert_eq!(CpuPriorityClass::from_dword(99), None);
    }

    #[test]
    fn selectable_levels_are_ordered_high_to_low() {
        assert_eq!(
            CpuPriorityClass::SELECTABLE_LEVELS,
            [
                CpuPriorityClass::High,
                CpuPriorityClass::AboveNormal,
                CpuPriorityClass::Normal,
                CpuPriorityClass::BelowNormal,
                CpuPriorityClass::Low,
            ]
        );
    }
}
