use crate::Theme;
use gpui::prelude::FluentBuilder;
use gpui::{
    ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, InteractiveElement, IntoElement,
    KeyDownEvent, MouseButton, ParentElement, Render, SharedString, StatefulInteractiveElement,
    Styled, Window, div, px,
};

#[derive(Debug, Clone)]
pub enum TextInputEvent {
    Change(String),
    Submit(String),
    Cancel,
}

/// Pure-GPUI single-line text input entity with focus management, caret navigation,
/// clipboard copy/paste, and keyboard shortcuts.
pub struct TextInput {
    id: SharedString,
    focus_handle: FocusHandle,
    value: String,
    cursor_byte: usize,
    placeholder: SharedString,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInput {
    pub fn new(
        id: impl Into<SharedString>,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            id: id.into(),
            focus_handle: cx.focus_handle(),
            value: String::new(),
            cursor_byte: 0,
            placeholder: placeholder.into(),
        }
    }

    pub fn text(&self) -> &str {
        &self.value
    }

    pub fn set_text(&mut self, text: impl Into<String>, cx: &mut Context<Self>) {
        self.value = text.into();
        self.cursor_byte = self.value.len();
        cx.emit(TextInputEvent::Change(self.value.clone()));
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.value.is_empty() {
            self.value.clear();
            self.cursor_byte = 0;
            cx.emit(TextInputEvent::Change(String::new()));
            cx.notify();
        }
    }

    pub fn focus(&self, window: &mut Window) {
        window.focus(&self.focus_handle);
    }

    fn prev_char_boundary(&self, idx: usize) -> usize {
        if idx == 0 {
            return 0;
        }
        let mut prev = idx - 1;
        while prev > 0 && !self.value.is_char_boundary(prev) {
            prev -= 1;
        }
        prev
    }

    fn next_char_boundary(&self, idx: usize) -> usize {
        if idx >= self.value.len() {
            return self.value.len();
        }
        let mut next = idx + 1;
        while next < self.value.len() && !self.value.is_char_boundary(next) {
            next += 1;
        }
        next
    }

    fn insert_str(&mut self, s: &str, cx: &mut Context<Self>) {
        let filtered: String = s.chars().filter(|c| !c.is_control()).collect();
        if filtered.is_empty() {
            return;
        }
        self.value.insert_str(self.cursor_byte, &filtered);
        self.cursor_byte += filtered.len();
        cx.emit(TextInputEvent::Change(self.value.clone()));
        cx.notify();
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;
        let ctrl_or_cmd = mods.control || mods.platform;

        if ctrl_or_cmd {
            match key {
                "v" | "V" => {
                    if let Some(item) = cx.read_from_clipboard() {
                        if let Some(text) = item.text() {
                            self.insert_str(&text, cx);
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                "c" | "C" => {
                    if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    cx.stop_propagation();
                    return;
                }
                "u" | "U" | "a" | "A" if key.eq_ignore_ascii_case("u") => {
                    self.clear(cx);
                    cx.stop_propagation();
                    return;
                }
                "backspace" => {
                    self.clear(cx);
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            }
        }

        match key {
            "enter" => {
                cx.emit(TextInputEvent::Submit(self.value.clone()));
                cx.stop_propagation();
            }
            "escape" => {
                if !self.value.is_empty() {
                    self.clear(cx);
                } else {
                    cx.emit(TextInputEvent::Cancel);
                }
                cx.stop_propagation();
            }
            "backspace" => {
                if self.cursor_byte > 0 {
                    let prev = self.prev_char_boundary(self.cursor_byte);
                    self.value.drain(prev..self.cursor_byte);
                    self.cursor_byte = prev;
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "delete" => {
                if self.cursor_byte < self.value.len() {
                    let next = self.next_char_boundary(self.cursor_byte);
                    self.value.drain(self.cursor_byte..next);
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "left" => {
                self.cursor_byte = self.prev_char_boundary(self.cursor_byte);
                cx.notify();
                cx.stop_propagation();
            }
            "right" => {
                self.cursor_byte = self.next_char_boundary(self.cursor_byte);
                cx.notify();
                cx.stop_propagation();
            }
            "home" => {
                self.cursor_byte = 0;
                cx.notify();
                cx.stop_propagation();
            }
            "end" => {
                self.cursor_byte = self.value.len();
                cx.notify();
                cx.stop_propagation();
            }
            _ => {
                if let Some(key_char) = &event.keystroke.key_char {
                    self.insert_str(key_char, cx);
                    cx.stop_propagation();
                } else if key == "space" {
                    self.insert_str(" ", cx);
                    cx.stop_propagation();
                }
            }
        }
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>().clone();
        let is_focused = self.focus_handle.is_focused(window);
        let is_empty = self.value.is_empty();

        let (before_cursor, after_cursor) = self.value.split_at(self.cursor_byte);
        let before = before_cursor.to_string();
        let after = after_cursor.to_string();
        let placeholder = self.placeholder.clone();
        let focus_handle = self.focus_handle.clone();

        div()
            .id(self.id.clone())
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_down(MouseButton::Left, move |_, window, _| {
                window.focus(&focus_handle);
            })
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .w_full()
            .h(px(34.0))
            .px_3()
            .rounded(px(7.0))
            .bg(theme.bg_input)
            .border_1()
            .border_color(if is_focused {
                theme.border_focus
            } else {
                theme.border_subtle
            })
            .cursor_text()
            .text_sm()
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_1()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .when(is_empty, |el| {
                        el.child(
                            div()
                                .flex()
                                .items_center()
                                .when(is_focused, |inner| {
                                    inner.child(
                                        div()
                                            .w(px(1.5))
                                            .h(px(15.0))
                                            .mr(px(1.0))
                                            .bg(theme.accent),
                                    )
                                })
                                .child(
                                    div()
                                        .text_color(theme.text_muted)
                                        .child(placeholder),
                                ),
                        )
                    })
                    .when(!is_empty, |el| {
                        el.text_color(theme.text_primary)
                            .child(before)
                            .when(is_focused, |inner| {
                                inner.child(div().w(px(1.5)).h(px(15.0)).bg(theme.accent))
                            })
                            .child(after)
                    }),
            )
            .when(!is_empty, |el| {
                el.child(
                    div()
                        .id(SharedString::from(format!("{}-clear", self.id)))
                        .px(px(5.0))
                        .py(px(1.0))
                        .rounded(px(4.0))
                        .text_xs()
                        .text_color(theme.text_muted)
                        .hover(|s| s.bg(theme.bg_surface_hover).text_color(theme.text_primary))
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.clear(cx);
                        }))
                        .child("×"),
                )
            })
    }
}
