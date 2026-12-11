use priority_core::CpuPriorityClass;
use gpui::{Global, Hsla, rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

impl ThemeMode {
    pub const fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

/// Application-wide GPUI Global design tokens (Windows 11 Mica-inspired palette).
#[derive(Debug, Clone)]
pub struct Theme {
    pub mode: ThemeMode,
    pub bg_window: Hsla,
    pub bg_titlebar: Hsla,
    pub bg_surface: Hsla,
    pub bg_surface_hover: Hsla,
    pub bg_elevated: Hsla,
    pub bg_input: Hsla,
    pub border_subtle: Hsla,
    pub border_strong: Hsla,
    pub border_focus: Hsla,
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_soft: Hsla,
    pub accent_text: Hsla,
    pub success: Hsla,
    pub success_soft: Hsla,
    pub warning: Hsla,
    pub warning_soft: Hsla,
    pub below_normal: Hsla,
    pub below_normal_soft: Hsla,
    pub low_priority: Hsla,
    pub low_priority_soft: Hsla,
    pub danger: Hsla,
    pub danger_soft: Hsla,
    pub danger_hover: Hsla,
}

impl Global for Theme {}

impl Theme {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }

    pub fn dark() -> Self {
        Self {
            mode: ThemeMode::Dark,
            bg_window: rgba(0x0f1117ff).into(),
            bg_titlebar: rgba(0x13161eff).into(),
            bg_surface: rgba(0x171b24ff).into(),
            bg_surface_hover: rgba(0x1e2330ff).into(),
            bg_elevated: rgba(0x1c212dff).into(),
            bg_input: rgba(0x0c0e14ff).into(),
            border_subtle: rgba(0x262c3aff).into(),
            border_strong: rgba(0x353d50ff).into(),
            border_focus: rgba(0x60a5faff).into(),
            text_primary: rgba(0xf3f6fcff).into(),
            text_secondary: rgba(0xa9b3c7ff).into(),
            text_muted: rgba(0x6c778eff).into(),
            accent: rgba(0x3b82f6ff).into(),
            accent_hover: rgba(0x2563ebff).into(),
            accent_soft: rgba(0x3b82f626).into(),
            accent_text: rgba(0xffffffff).into(),
            success: rgba(0x34d399ff).into(),
            success_soft: rgba(0x10b98124).into(),
            warning: rgba(0xfbbf24ff).into(),
            warning_soft: rgba(0xf59e0b24).into(),
            below_normal: rgba(0x38bdf8ff).into(),
            below_normal_soft: rgba(0x0ea5e924).into(),
            low_priority: rgba(0xa78bfaff).into(),
            low_priority_soft: rgba(0x8b5cf624).into(),
            danger: rgba(0xf87171ff).into(),
            danger_soft: rgba(0xef444424).into(),
            danger_hover: rgba(0xdc2626ff).into(),
        }
    }

    pub fn light() -> Self {
        Self {
            mode: ThemeMode::Light,
            bg_window: rgba(0xf4f6faff).into(),
            bg_titlebar: rgba(0xebeff6ff).into(),
            bg_surface: rgba(0xffffffff).into(),
            bg_surface_hover: rgba(0xf1f5f9ff).into(),
            bg_elevated: rgba(0xf8fafcff).into(),
            bg_input: rgba(0xffffffff).into(),
            border_subtle: rgba(0xe2e8f0ff).into(),
            border_strong: rgba(0xcbd5e1ff).into(),
            border_focus: rgba(0x2563ebff).into(),
            text_primary: rgba(0x0f172aff).into(),
            text_secondary: rgba(0x475569ff).into(),
            text_muted: rgba(0x64748bff).into(),
            accent: rgba(0x2563ebff).into(),
            accent_hover: rgba(0x1d4ed8ff).into(),
            accent_soft: rgba(0x2563eb1a).into(),
            accent_text: rgba(0xffffffff).into(),
            success: rgba(0x059669ff).into(),
            success_soft: rgba(0x0596691a).into(),
            warning: rgba(0xd97706ff).into(),
            warning_soft: rgba(0xd977061a).into(),
            below_normal: rgba(0x0284c7ff).into(),
            below_normal_soft: rgba(0x0284c71a).into(),
            low_priority: rgba(0x7c3aedff).into(),
            low_priority_soft: rgba(0x7c3aed1a).into(),
            danger: rgba(0xdc2626ff).into(),
            danger_soft: rgba(0xdc26261a).into(),
            danger_hover: rgba(0xb91c1cff).into(),
        }
    }

    /// Returns `(foreground, background_tint)` semantic colors for a CPU priority level.
    pub fn priority_colors(&self, level: CpuPriorityClass) -> (Hsla, Hsla) {
        match level {
            CpuPriorityClass::High => (self.success, self.success_soft),
            CpuPriorityClass::AboveNormal => (self.warning, self.warning_soft),
            CpuPriorityClass::Normal => (self.text_secondary, self.bg_elevated),
            CpuPriorityClass::BelowNormal => (self.below_normal, self.below_normal_soft),
            CpuPriorityClass::Low => (self.low_priority, self.low_priority_soft),
            CpuPriorityClass::Realtime => (self.danger, self.danger_soft),
        }
    }
}
