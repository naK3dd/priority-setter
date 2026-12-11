# GPUI Production Patterns & Pitfalls (`gpui 0.2.2`)

This guide documents the GPUI architecture patterns used across `priority-ui` and `priority-app`, including critical Windows-specific subtleties discovered during development.

## 1. Global Theme Reactivity & Popover Picker

`Theme` implements `gpui::Global` and is installed once in `main.rs` via `cx.set_global(Theme::for_flavor(CatppuccinFlavor::Mocha))`.

- Any `Render` view or child entity reads tokens via `cx.global::<Theme>().clone()`.
- All four official Catppuccin flavors (**Latte**, **Frappé**, **Macchiato**, **Mocha**) are selectable from the titlebar color palette wheel popover (or cycled via `Ctrl+T`), calling `cx.set_global(Theme::for_flavor(flavor))` followed by `cx.notify()` to re-render the entire tree instantaneously.
- The theme picker renders as a top-level `absolute().inset_0()` backdrop layer inside the `.relative()` root container, dismissing cleanly on outside clicks while stopping mouse-down propagation inside the menu card.

## 2. Custom `TextInput` Entity Pattern

`priority-ui::TextInput` is a self-contained GPUI `Entity<TextInput>` implementing both `Focusable` and `EventEmitter<TextInputEvent>`:

- **Focus**: Tracks its own `FocusHandle` (`cx.focus_handle()`), focuses on left-click (`window.focus(&focus_handle)`), and exposes `.focus(window)` for keyboard shortcuts (`Ctrl+K`).
- **Keyboard & Clipboard**: Handles printable text (`keystroke.key_char` + `"space"`), UTF-8-safe caret navigation (`prev_char_boundary` / `next_char_boundary`), `Backspace`, `Delete`, `Home`, `End`, `Escape`, `Enter`, `Ctrl+V` (`cx.read_from_clipboard()`), and `Ctrl+C` (`cx.write_to_clipboard()`).
- **Decoupled Events**: Emits `TextInputEvent::{Change, Submit, Cancel}`. Parent views subscribe via `cx.subscribe_in(&entity, window, ...)` and store the returned `Subscription` in `_subscriptions` so subscriptions live as long as the workspace.

## 3. Critical Windows Invariant: `track_focus` vs. Native Window Dragging

> **Rule**: Never place `.track_focus(...)` on an ancestor `div()` that wraps a `WindowControlArea::Drag` titlebar on Windows.

### Why This Happens in GPUI `0.2.2`

1. On Windows, `WindowControlArea::Drag` causes `WM_NCHITTEST` to return `HTCAPTION`.
2. When the user presses the left mouse button on the titlebar, Windows sends `WM_NCLBUTTONDOWN`.
3. GPUI's `handle_nc_mouse_down_msg` (`platform/windows/events.rs`) dispatches a `MouseDownEvent` into the element tree and inspects `let handled = !result.propagate || result.default_prevented;`. If `handled` is `true`, GPUI returns `Some(0)` and **skips `DefWindowProcW`**, preventing native window dragging, double-click maximize/restore, and Aero Snap.
4. Any `div()` with `.track_focus(&handle)` registers a bubble `MouseDownEvent` handler (`elements/div.rs`) that calls `window.prevent_default()`.
5. Therefore, `.track_focus(&self.focus_handle)` **must** be placed on the **main body container below the titlebar**, while `.key_context("PrioritySetterWorkspace")` and `.on_action(...)` remain on the outer root `div()`. Focusing `workspace.focus_handle` at startup (`window.focus(&workspace.focus_handle)`) ensures global shortcuts work immediately on launch.

## 4. `WindowControlArea` Hit-Test Layering

GPUI evaluates `window_control_hitboxes` in `window.rs` by checking `window.mouse_hit_test.ids.contains(&hitbox.id)`.

- Place `WindowControlArea::Drag` on the **non-button left/center flex region** (`flex_1().h_full().pl_3()`) rather than on the parent container wrapping header buttons (`Theme`, `Sync`, `─`, `✕`).
- This guarantees 100% drag coverage from the left and top edges right up to the header controls without stealing clicks from interactive buttons.

## 5. Non-Blocking Async Tasks & Timers

- **Timed Toasts**: Stored in `_toast_timer: Option<Task<()>>`. Assigning a new `Task` automatically cancels the previous timer when dropped, preventing stale timers from dismissing newer toasts.
- **Background Win32 Dialogs**: `browse_executable` guards against re-entrancy (`self.is_browsing`), spawns `picker.pick_executable()` on `cx.background_executor()`, and applies the result back on the UI thread via `this.update_in(cx, ...)`.

## 6. Actions & Keybindings

Global shortcuts are declared with `gpui::actions!(priority_setter, [...])` in `actions.rs`, bound via `cx.bind_keys([...])`, and handled declaratively via `.on_action(cx.listener(...))` on the root workspace element.
