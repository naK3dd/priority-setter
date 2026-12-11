use crate::{CpuPriorityClass, PresetEntry};

/// Curated presets capturing real-world launcher + binary pairings and anti-cheat notes.
pub fn builtin_presets() -> &'static [PresetEntry] {
    &[
        PresetEntry {
            title: "Call of Duty (HQ + Launcher)",
            category: "FPS · Paired Executables",
            executables: &["cod.exe", "Call of Duty Launcher.exe"],
            recommended: CpuPriorityClass::High,
            note: "Both the launcher and game binary should be configured so priority persists when launched.",
            anti_cheat_caution: true,
        },
        PresetEntry {
            title: "Counter-Strike 2",
            category: "FPS · Competitive",
            executables: &["cs2.exe"],
            recommended: CpuPriorityClass::High,
            note: "Applies cleanly via IFEO without needing launch flags.",
            anti_cheat_caution: false,
        },
        PresetEntry {
            title: "Apex Legends",
            category: "FPS · Battle Royale",
            executables: &["r5apex.exe", "r5apex_dx12.exe"],
            recommended: CpuPriorityClass::AboveNormal,
            note: "Easy Anti-Cheat may block runtime priority edits; IFEO applies at process creation.",
            anti_cheat_caution: true,
        },
        PresetEntry {
            title: "Fortnite",
            category: "FPS · Battle Royale",
            executables: &[
                "FortniteClient-Win64-Shipping.exe",
                "FortniteLauncher.exe",
            ],
            recommended: CpuPriorityClass::High,
            note: "Set both shipping client and launcher. Some anti-cheat builds may override High.",
            anti_cheat_caution: true,
        },
        PresetEntry {
            title: "OBS Studio",
            category: "Creator · Streaming",
            executables: &["obs64.exe"],
            recommended: CpuPriorityClass::AboveNormal,
            note: "Above Normal prevents encoder frame drops without starving your game.",
            anti_cheat_caution: false,
        },
    ]
}
