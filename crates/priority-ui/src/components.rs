use crate::Theme;
use priority_core::CpuPriorityClass;
use gpui::prelude::FluentBuilder;
use gpui::{
    ClickEvent, ElementId, Hsla, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Success,
    Warning,
    Error,
    Info,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub kind: ToastKind,
    pub text: SharedString,
}

impl ToastMessage {
    pub fn success(text: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Success,
            text: text.into(),
        }
    }

    pub fn warning(text: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Warning,
            text: text.into(),
        }
    }

    pub fn error(text: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Error,
            text: text.into(),
        }
    }

    pub fn info(text: impl Into<SharedString>) -> Self {
        Self {
            kind: ToastKind::Info,
            text: text.into(),
        }
    }
}

/// Renders a polished pill badge.
pub fn badge(label: impl Into<SharedString>, fg: Hsla, bg: Hsla) -> gpui::Div {
    div()
        .px(px(8.0))
        .py(px(2.0))
        .rounded(px(999.0))
        .bg(bg)
        .text_color(fg)
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .whitespace_nowrap()
        .child(label.into())
}

/// Renders a semantic badge for a `CpuPriorityClass`.
pub fn priority_badge(level: CpuPriorityClass, theme: &Theme) -> gpui::Div {
    let (fg, bg) = theme.priority_colors(level);
    badge(level.label(), fg, bg)
}

/// Renders a styled interactive button.
pub fn button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    variant: ButtonVariant,
    disabled: bool,
    theme: &Theme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (bg, hover_bg, fg, border) = match variant {
        ButtonVariant::Primary => (
            theme.accent,
            theme.accent_hover,
            theme.accent_text,
            theme.accent,
        ),
        ButtonVariant::Secondary => (
            theme.bg_elevated,
            theme.bg_surface_hover,
            theme.text_primary,
            theme.border_subtle,
        ),
        ButtonVariant::Ghost => (
            gpui::transparent_black(),
            theme.bg_surface_hover,
            theme.text_secondary,
            gpui::transparent_black(),
        ),
        ButtonVariant::Danger => (
            theme.danger_soft,
            theme.danger_hover,
            theme.danger,
            theme.danger_soft,
        ),
    };

    let hover_fg = match variant {
        ButtonVariant::Danger => theme.accent_text,
        ButtonVariant::Ghost => theme.text_primary,
        _ => fg,
    };

    div()
        .id(id.into())
        .flex()
        .items_center()
        .justify_center()
        .h(px(30.0))
        .px(px(12.0))
        .rounded(px(6.0))
        .bg(bg)
        .border_1()
        .border_color(border)
        .text_xs()
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(fg)
        .whitespace_nowrap()
        .when(disabled, |el| el.opacity(0.45))
        .when(!disabled, |el| {
            el.cursor_pointer()
                .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
                .on_click(on_click)
        })
        .child(label.into())
}

/// Renders a compact elevated surface card.
pub fn card(theme: &Theme) -> gpui::Div {
    div()
        .rounded(px(10.0))
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border_subtle)
}

/// Renders a crisp 16×16 circular 6-color Catppuccin palette wheel icon.
pub fn color_palette_wheel_icon(theme: &Theme) -> gpui::Div {
    // 6 dots arranged on a 5.5px-radius circle centered in a 16×16 box (dot diameter = 4.5px)
    const POSITIONS: [(f32, f32); 6] = [
        (5.75, 0.25),  // 12 o'clock (Red)
        (10.51, 3.00), //  2 o'clock (Peach)
        (10.51, 8.50), //  4 o'clock (Yellow)
        (5.75, 11.25), //  6 o'clock (Green)
        (0.99, 8.50),  //  8 o'clock (Sky)
        (0.99, 3.00),  // 10 o'clock (Mauve)
    ];

    let mut wheel = div().relative().w(px(16.0)).h(px(16.0));
    for (idx, (left, top)) in POSITIONS.into_iter().enumerate() {
        wheel = wheel.child(
            div()
                .absolute()
                .left(px(left))
                .top(px(top))
                .w(px(4.5))
                .h(px(4.5))
                .rounded(px(999.0))
                .bg(theme.wheel[idx]),
        );
    }
    wheel
}

/// Renders a floating toast notification banner.
pub fn toast_banner(
    toast: &ToastMessage,
    theme: &Theme,
    on_dismiss: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let (fg, bg) = match toast.kind {
        ToastKind::Success => (theme.success, theme.success_soft),
        ToastKind::Warning => (theme.warning, theme.warning_soft),
        ToastKind::Error => (theme.danger, theme.danger_soft),
        ToastKind::Info => (theme.accent, theme.accent_soft),
    };

    div()
        .flex()
        .items_center()
        .justify_between()
        .gap_3()
        .px_3()
        .py(px(8.0))
        .rounded(px(8.0))
        .bg(theme.bg_elevated)
        .border_1()
        .border_color(fg)
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .flex_1()
                .child(div().w(px(8.0)).h(px(8.0)).rounded(px(999.0)).bg(fg))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_primary)
                        .child(toast.text.clone()),
                ),
        )
        .child(
            div()
                .id("toast-dismiss")
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(4.0))
                .bg(bg)
                .text_xs()
                .text_color(fg)
                .cursor_pointer()
                .on_click(on_dismiss)
                .child("×"),
        )
}
