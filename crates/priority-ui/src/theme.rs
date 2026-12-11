use gpui::{Global, Hsla, rgba};
use priority_core::CpuPriorityClass;

/// All four official Catppuccin palette flavors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatppuccinFlavor {
    Latte,
    Frappe,
    Macchiato,
    Mocha,
}

impl CatppuccinFlavor {
    pub const ALL: [Self; 4] = [Self::Latte, Self::Frappe, Self::Macchiato, Self::Mocha];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Latte => "Latte",
            Self::Frappe => "Frappé",
            Self::Macchiato => "Macchiato",
            Self::Mocha => "Mocha",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Latte => "Light",
            Self::Frappe => "Muted Dark",
            Self::Macchiato => "Medium Dark",
            Self::Mocha => "Deep Dark",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Mocha => Self::Macchiato,
            Self::Macchiato => Self::Frappe,
            Self::Frappe => Self::Latte,
            Self::Latte => Self::Mocha,
        }
    }

    /// Four signature swatches `[base, blue, green, mauve]` for the flavor picker UI.
    pub fn swatches(self) -> [Hsla; 4] {
        match self {
            Self::Latte => [
                rgba(0xeff1f5ff).into(),
                rgba(0x1e66f5ff).into(),
                rgba(0x40a02bff).into(),
                rgba(0x8839efff).into(),
            ],
            Self::Frappe => [
                rgba(0x303446ff).into(),
                rgba(0x8caaeef0).into(),
                rgba(0xa6d189ff).into(),
                rgba(0xca9ee6ff).into(),
            ],
            Self::Macchiato => [
                rgba(0x24273aff).into(),
                rgba(0x8aadf4ff).into(),
                rgba(0xa6da95ff).into(),
                rgba(0xc6a0f6ff).into(),
            ],
            Self::Mocha => [
                rgba(0x1e1e2eff).into(),
                rgba(0x89b4faff).into(),
                rgba(0xa6e3a1ff).into(),
                rgba(0xcba6f7ff).into(),
            ],
        }
    }
}

/// Application-wide GPUI Global design tokens backed by official Catppuccin palettes.
#[derive(Debug, Clone)]
pub struct Theme {
    pub flavor: CatppuccinFlavor,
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
    /// Six rainbow wheel dots `[red, peach, yellow, green, sky, mauve]` for the palette icon.
    pub wheel: [Hsla; 6],
}

impl Global for Theme {}

impl Theme {
    pub fn for_flavor(flavor: CatppuccinFlavor) -> Self {
        match flavor {
            CatppuccinFlavor::Latte => Self::latte(),
            CatppuccinFlavor::Frappe => Self::frappe(),
            CatppuccinFlavor::Macchiato => Self::macchiato(),
            CatppuccinFlavor::Mocha => Self::mocha(),
        }
    }

    pub fn latte() -> Self {
        Self {
            flavor: CatppuccinFlavor::Latte,
            bg_window: rgba(0xeff1f5ff).into(),         // Base
            bg_titlebar: rgba(0xe6e9efff).into(),       // Mantle
            bg_surface: rgba(0xfafbfdff).into(),        // Elevated card on Latte
            bg_surface_hover: rgba(0xe6e9efff).into(),  // Mantle
            bg_elevated: rgba(0xdce0e8ff).into(),       // Crust
            bg_input: rgba(0xffffffff).into(),          // Pure light input
            border_subtle: rgba(0xccd0daff).into(),     // Surface0
            border_strong: rgba(0xbcc0ccff).into(),     // Surface1
            border_focus: rgba(0x1e66f5ff).into(),      // Blue
            text_primary: rgba(0x4c4f69ff).into(),      // Text
            text_secondary: rgba(0x5c5f77ff).into(),    // Subtext1
            text_muted: rgba(0x6c6f85ff).into(),        // Subtext0
            accent: rgba(0x1e66f5ff).into(),            // Blue
            accent_hover: rgba(0x7287fdff).into(),      // Lavender
            accent_soft: rgba(0x1e66f51c).into(),
            accent_text: rgba(0xffffffff).into(),
            success: rgba(0x40a02bff).into(),           // Green
            success_soft: rgba(0x40a02b1c).into(),
            warning: rgba(0xfe640bff).into(),           // Peach
            warning_soft: rgba(0xfe640b1c).into(),
            below_normal: rgba(0x04a5e5ff).into(),      // Sky
            below_normal_soft: rgba(0x04a5e51c).into(),
            low_priority: rgba(0x8839efff).into(),      // Mauve
            low_priority_soft: rgba(0x8839ef1c).into(),
            danger: rgba(0xd20f39ff).into(),            // Red
            danger_soft: rgba(0xd20f391c).into(),
            danger_hover: rgba(0xe64553ff).into(),      // Maroon
            wheel: [
                rgba(0xd20f39ff).into(), // Red
                rgba(0xfe640bff).into(), // Peach
                rgba(0xdf8e1dff).into(), // Yellow
                rgba(0x40a02bff).into(), // Green
                rgba(0x04a5e5ff).into(), // Sky
                rgba(0x8839efff).into(), // Mauve
            ],
        }
    }

    pub fn frappe() -> Self {
        Self {
            flavor: CatppuccinFlavor::Frappe,
            bg_window: rgba(0x303446ff).into(),         // Base
            bg_titlebar: rgba(0x292c3cff).into(),       // Mantle
            bg_surface: rgba(0x383c50ff).into(),        // Soft surface
            bg_surface_hover: rgba(0x414559ff).into(),  // Surface0
            bg_elevated: rgba(0x414559ff).into(),       // Surface0
            bg_input: rgba(0x232634ff).into(),          // Crust
            border_subtle: rgba(0x51576dff).into(),     // Surface1
            border_strong: rgba(0x626880ff).into(),     // Surface2
            border_focus: rgba(0x8caaeeff).into(),      // Blue
            text_primary: rgba(0xc6d0f5ff).into(),      // Text
            text_secondary: rgba(0xb5bfe2ff).into(),    // Subtext1
            text_muted: rgba(0x838ba7ff).into(),        // Overlay1
            accent: rgba(0x8caaeeff).into(),            // Blue
            accent_hover: rgba(0xbabbf1ff).into(),      // Lavender
            accent_soft: rgba(0x8caaee26).into(),
            accent_text: rgba(0x232634ff).into(),       // Crust
            success: rgba(0xa6d189ff).into(),           // Green
            success_soft: rgba(0xa6d18924).into(),
            warning: rgba(0xef9f76ff).into(),           // Peach
            warning_soft: rgba(0xef9f7624).into(),
            below_normal: rgba(0x99d1dbff).into(),      // Sky
            below_normal_soft: rgba(0x99d1db24).into(),
            low_priority: rgba(0xca9ee6ff).into(),      // Mauve
            low_priority_soft: rgba(0xca9ee624).into(),
            danger: rgba(0xe78284ff).into(),            // Red
            danger_soft: rgba(0xe7828424).into(),
            danger_hover: rgba(0xea999cff).into(),      // Maroon
            wheel: [
                rgba(0xe78284ff).into(), // Red
                rgba(0xef9f76ff).into(), // Peach
                rgba(0xe5c890ff).into(), // Yellow
                rgba(0xa6d189ff).into(), // Green
                rgba(0x99d1dbff).into(), // Sky
                rgba(0xca9ee6ff).into(), // Mauve
            ],
        }
    }

    pub fn macchiato() -> Self {
        Self {
            flavor: CatppuccinFlavor::Macchiato,
            bg_window: rgba(0x24273aff).into(),         // Base
            bg_titlebar: rgba(0x1e2030ff).into(),       // Mantle
            bg_surface: rgba(0x2b2f45ff).into(),        // Soft surface
            bg_surface_hover: rgba(0x363a4fff).into(),  // Surface0
            bg_elevated: rgba(0x363a4fff).into(),       // Surface0
            bg_input: rgba(0x181926ff).into(),          // Crust
            border_subtle: rgba(0x494d64ff).into(),     // Surface1
            border_strong: rgba(0x5b6078ff).into(),     // Surface2
            border_focus: rgba(0x8aadf4ff).into(),      // Blue
            text_primary: rgba(0xcad3f5ff).into(),      // Text
            text_secondary: rgba(0xb8c0e0ff).into(),    // Subtext1
            text_muted: rgba(0x8087a2ff).into(),        // Overlay1
            accent: rgba(0x8aadf4ff).into(),            // Blue
            accent_hover: rgba(0xb7bdf8ff).into(),      // Lavender
            accent_soft: rgba(0x8aadf426).into(),
            accent_text: rgba(0x181926ff).into(),       // Crust
            success: rgba(0xa6da95ff).into(),           // Green
            success_soft: rgba(0xa6da9524).into(),
            warning: rgba(0xf5a97fff).into(),           // Peach
            warning_soft: rgba(0xf5a97f24).into(),
            below_normal: rgba(0x91d7e3ff).into(),      // Sky
            below_normal_soft: rgba(0x91d7e324).into(),
            low_priority: rgba(0xc6a0f6ff).into(),      // Mauve
            low_priority_soft: rgba(0xc6a0f624).into(),
            danger: rgba(0xed8796ff).into(),            // Red
            danger_soft: rgba(0xed879624).into(),
            danger_hover: rgba(0xee99a0ff).into(),      // Maroon
            wheel: [
                rgba(0xed8796ff).into(), // Red
                rgba(0xf5a97fff).into(), // Peach
                rgba(0xeed49fff).into(), // Yellow
                rgba(0xa6da95ff).into(), // Green
                rgba(0x91d7e3ff).into(), // Sky
                rgba(0xc6a0f6ff).into(), // Mauve
            ],
        }
    }

    pub fn mocha() -> Self {
        Self {
            flavor: CatppuccinFlavor::Mocha,
            bg_window: rgba(0x1e1e2eff).into(),         // Base
            bg_titlebar: rgba(0x181825ff).into(),       // Mantle
            bg_surface: rgba(0x252538ff).into(),        // Soft surface
            bg_surface_hover: rgba(0x313244ff).into(),  // Surface0
            bg_elevated: rgba(0x313244ff).into(),       // Surface0
            bg_input: rgba(0x11111bff).into(),          // Crust
            border_subtle: rgba(0x45475aff).into(),     // Surface1
            border_strong: rgba(0x585b70ff).into(),     // Surface2
            border_focus: rgba(0x89b4faff).into(),      // Blue
            text_primary: rgba(0xcdd6f4ff).into(),      // Text
            text_secondary: rgba(0xbac2deff).into(),    // Subtext1
            text_muted: rgba(0x7f849cff).into(),        // Overlay1
            accent: rgba(0x89b4faff).into(),            // Blue
            accent_hover: rgba(0xb4befeff).into(),      // Lavender
            accent_soft: rgba(0x89b4fa26).into(),
            accent_text: rgba(0x11111bff).into(),       // Crust
            success: rgba(0xa6e3a1ff).into(),           // Green
            success_soft: rgba(0xa6e3a124).into(),
            warning: rgba(0xfab387ff).into(),           // Peach
            warning_soft: rgba(0xfab38724).into(),
            below_normal: rgba(0x89dcebff).into(),      // Sky
            below_normal_soft: rgba(0x89dceb24).into(),
            low_priority: rgba(0xcba6f7ff).into(),      // Mauve
            low_priority_soft: rgba(0xcba6f724).into(),
            danger: rgba(0xf38ba8ff).into(),            // Red
            danger_soft: rgba(0xf38ba824).into(),
            danger_hover: rgba(0xeba0acff).into(),      // Maroon
            wheel: [
                rgba(0xf38ba8ff).into(), // Red
                rgba(0xfab387ff).into(), // Peach
                rgba(0xf9e2afff).into(), // Yellow
                rgba(0xa6e3a1ff).into(), // Green
                rgba(0x89dcebff).into(), // Sky
                rgba(0xcba6f7ff).into(), // Mauve
            ],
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
