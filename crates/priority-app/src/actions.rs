use gpui::{App, KeyBinding, actions};

actions!(
    priority_setter,
    [
        Refresh,
        ToggleTheme,
        FocusInput,
        BrowseExecutable,
        SwitchToRules,
        SwitchToProcesses,
        SwitchToReadMe,
        Quit,
    ]
);

pub fn register_keybindings(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("ctrl-r", Refresh, None),
        KeyBinding::new("f5", Refresh, None),
        KeyBinding::new("ctrl-t", ToggleTheme, None),
        KeyBinding::new("ctrl-k", FocusInput, None),
        KeyBinding::new("ctrl-o", BrowseExecutable, None),
        KeyBinding::new("ctrl-1", SwitchToRules, None),
        KeyBinding::new("ctrl-2", SwitchToProcesses, None),
        KeyBinding::new("ctrl-3", SwitchToReadMe, None),
        KeyBinding::new("ctrl-q", Quit, None),
    ]);
}
