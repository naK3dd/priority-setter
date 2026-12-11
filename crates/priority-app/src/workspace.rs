use crate::actions::{
    BrowseExecutable, FocusInput, Quit, Refresh, SwitchToProcesses, SwitchToReadMe, SwitchToRules,
    ToggleTheme,
};
use crate::services::AppServices;
use priority_core::{
    CpuPriorityClass, ExecutableName, PriorityRule, PrivilegeStatus, RunningProcess,
};
use priority_ui::components::{badge, button, card, priority_badge, toast_banner};
use priority_ui::{
    ButtonVariant, CatppuccinFlavor, TextInput, TextInputEvent, Theme, ToastMessage,
    color_palette_wheel_icon,
};
use gpui::prelude::FluentBuilder;
use gpui::{
    AppContext, Context, Entity, FocusHandle, Focusable, FontWeight, Image, ImageFormat,
    InteractiveElement, IntoElement, MouseButton, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Subscription, Task, Window, WindowControlArea, div, img,
    px,
};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tracing::{error, info, warn};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Rules,
    Processes,
    ReadMe,
}

pub struct PrioritySetterWorkspace {
    services: AppServices,
    focus_handle: FocusHandle,
    app_icon: Arc<Image>,
    privilege_status: PrivilegeStatus,
    active_tab: ActiveTab,
    theme_menu_open: bool,

    // Domain data
    rules: Vec<PriorityRule>,
    rule_lookup: HashMap<String, CpuPriorityClass>,
    processes: Vec<RunningProcess>,

    // Quick-add & filter state
    exe_input: Entity<TextInput>,
    filter_input: Entity<TextInput>,
    selected_priority: CpuPriorityClass,
    filter_query: String,

    // Toast feedback & async tasks
    toast: Option<ToastMessage>,
    _toast_timer: Option<Task<()>>,
    is_browsing: bool,
    _browse_task: Option<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Focusable for PrioritySetterWorkspace {
    fn focus_handle(&self, _cx: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl PrioritySetterWorkspace {
    pub fn new(
        services: AppServices,
        elevation_declined: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let focus_handle = cx.focus_handle();
        let privilege_status = services.privilege.status();

        let exe_input = cx.new(|cx| TextInput::new("exe-input", "cod.exe or browse...", cx));
        let filter_input =
            cx.new(|cx| TextInput::new("filter-input", "Filter executables...", cx));

        let mut subscriptions = Vec::new();
        subscriptions.push(cx.subscribe_in(
            &exe_input,
            window,
            |this, _, event: &TextInputEvent, _window, cx| {
                if let TextInputEvent::Submit(raw) = event {
                    this.apply_from_input(raw.clone(), cx);
                }
            },
        ));
        subscriptions.push(cx.subscribe_in(
            &filter_input,
            window,
            |this, _, event: &TextInputEvent, _window, cx| {
                if let TextInputEvent::Change(q) = event {
                    this.filter_query = q.trim().to_ascii_lowercase();
                    cx.notify();
                }
            },
        ));

        let app_icon = Arc::new(Image::from_bytes(
            ImageFormat::Webp,
            include_bytes!("../../../assets/icons/app.webp").to_vec(),
        ));

        let mut workspace = Self {
            services,
            focus_handle,
            app_icon,
            privilege_status,
            active_tab: ActiveTab::Rules,
            theme_menu_open: false,
            rules: Vec::new(),
            rule_lookup: HashMap::new(),
            processes: Vec::new(),
            exe_input,
            filter_input,
            selected_priority: CpuPriorityClass::High,
            filter_query: String::new(),
            toast: None,
            _toast_timer: None,
            is_browsing: false,
            _browse_task: None,
            _subscriptions: subscriptions,
        };

        workspace.refresh_all(cx);
        window.focus(&workspace.focus_handle);
        if elevation_declined && !workspace.privilege_status.is_elevated() {
            workspace.show_toast(
                ToastMessage::warning(
                    "UAC prompt was declined — running in read-only mode. Click 'Elevate' anytime.",
                ),
                cx,
            );
        }
        workspace
    }

    fn refresh_all(&mut self, cx: &mut Context<Self>) {
        self.privilege_status = self.services.privilege.status();

        match self.services.store.list_rules() {
            Ok(rules) => {
                self.rule_lookup = rules
                    .iter()
                    .map(|r| (r.executable.as_str().to_ascii_lowercase(), r.priority))
                    .collect();
                self.rules = rules;
            }
            Err(err) => {
                error!(error = %err, "Failed to enumerate IFEO rules");
                self.show_toast(ToastMessage::error(err.to_string()), cx);
            }
        }

        match self.services.processes.list_running_processes() {
            Ok(procs) => {
                self.processes = procs;
            }
            Err(err) => {
                warn!(error = %err, "Failed to enumerate running processes");
            }
        }

        cx.notify();
    }

    fn show_toast(&mut self, message: ToastMessage, cx: &mut Context<Self>) {
        self.toast = Some(message);
        self._toast_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(Duration::from_secs(4)).await;
            let _ = this.update(cx, |workspace, cx| {
                workspace.toast = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn apply_from_input(&mut self, raw: String, cx: &mut Context<Self>) {
        match ExecutableName::parse(&raw) {
            Ok(exe) => {
                let priority = self.selected_priority;
                if self.apply_priority(&exe, priority, cx) {
                    self.exe_input.update(cx, |input, cx| input.clear(cx));
                }
            }
            Err(err) => {
                self.show_toast(ToastMessage::warning(err.to_string()), cx);
            }
        }
    }

    fn apply_priority(
        &mut self,
        exe: &ExecutableName,
        priority: CpuPriorityClass,
        cx: &mut Context<Self>,
    ) -> bool {
        if !self.privilege_status.is_elevated() {
            self.show_toast(
                ToastMessage::warning(
                    "Read-only mode: click 'Elevate' in the header to write HKLM registry keys.",
                ),
                cx,
            );
            return false;
        }

        match self.services.store.set_priority(exe, priority) {
            Ok(()) => {
                info!(exe = %exe, priority = %priority, "Priority applied");
                self.refresh_all(cx);
                self.show_toast(
                    ToastMessage::success(format!("Set {} -> {}", exe, priority.label())),
                    cx,
                );
                true
            }
            Err(err) => {
                error!(exe = %exe, error = %err, "Failed to apply priority");
                self.show_toast(ToastMessage::error(err.to_string()), cx);
                false
            }
        }
    }

    fn remove_priority(&mut self, exe: &ExecutableName, cx: &mut Context<Self>) {
        if !self.privilege_status.is_elevated() {
            self.show_toast(
                ToastMessage::warning(
                    "Read-only mode: click 'Elevate' in the header to remove HKLM registry keys.",
                ),
                cx,
            );
            return;
        }

        match self.services.store.remove_priority(exe) {
            Ok(()) => {
                info!(exe = %exe, "Priority removed");
                self.refresh_all(cx);
                self.show_toast(
                    ToastMessage::info(format!("Removed priority key for {}", exe)),
                    cx,
                );
            }
            Err(err) => {
                error!(exe = %exe, error = %err, "Failed to remove priority");
                self.show_toast(ToastMessage::error(err.to_string()), cx);
            }
        }
    }

    fn request_elevation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match self.services.privilege.relaunch_elevated() {
            Ok(()) => {
                window.remove_window();
                cx.quit();
            }
            Err(err) => {
                warn!(error = %err, "UAC elevation cancelled or failed");
                self.show_toast(
                    ToastMessage::warning("UAC elevation was cancelled or blocked."),
                    cx,
                );
            }
        }
    }

    fn select_theme(&mut self, flavor: CatppuccinFlavor, cx: &mut Context<Self>) {
        cx.set_global(Theme::for_flavor(flavor));
        self.theme_menu_open = false;
        cx.notify();
    }

    fn cycle_theme(&mut self, cx: &mut Context<Self>) {
        let next = cx.global::<Theme>().flavor.next();
        cx.set_global(Theme::for_flavor(next));
        self.show_toast(
            ToastMessage::info(format!("Theme: Catppuccin {}", next.label())),
            cx,
        );
    }

    fn browse_executable(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.is_browsing {
            return;
        }
        self.is_browsing = true;
        cx.notify();

        let picker = self.services.file_picker.clone();
        self._browse_task = Some(cx.spawn_in(window, async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { picker.pick_executable() })
                .await;

            let _ = this.update_in(cx, |workspace, window, cx| {
                workspace.is_browsing = false;
                match result {
                    Ok(Some(exe)) => {
                        let name = exe.as_str().to_string();
                        workspace.exe_input.update(cx, |input, cx| {
                            input.set_text(name.clone(), cx);
                        });
                        workspace.exe_input.read(cx).focus(window);
                        workspace.show_toast(
                            ToastMessage::info(format!(
                                "Selected {} — pick a priority and click Apply",
                                name
                            )),
                            cx,
                        );
                    }
                    Ok(None) => {
                        cx.notify();
                    }
                    Err(err) => {
                        workspace.show_toast(ToastMessage::error(err.to_string()), cx);
                    }
                }
            });
        }));
    }

    // --- Action handlers ---

    fn on_refresh(&mut self, _: &Refresh, _window: &mut Window, cx: &mut Context<Self>) {
        self.refresh_all(cx);
        self.show_toast(
            ToastMessage::info(format!(
                "Synced {} rules & {} running processes",
                self.rules.len(),
                self.processes.len()
            )),
            cx,
        );
    }

    fn on_toggle_theme(&mut self, _: &ToggleTheme, _window: &mut Window, cx: &mut Context<Self>) {
        self.cycle_theme(cx);
    }

    fn on_focus_input(&mut self, _: &FocusInput, window: &mut Window, cx: &mut Context<Self>) {
        self.exe_input.read(cx).focus(window);
    }

    fn on_browse_executable(
        &mut self,
        _: &BrowseExecutable,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.browse_executable(window, cx);
    }

    fn on_switch_rules(&mut self, _: &SwitchToRules, _window: &mut Window, cx: &mut Context<Self>) {
        self.active_tab = ActiveTab::Rules;
        cx.notify();
    }

    fn on_switch_processes(
        &mut self,
        _: &SwitchToProcesses,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_tab = ActiveTab::Processes;
        cx.notify();
    }

    fn on_switch_read_me(
        &mut self,
        _: &SwitchToReadMe,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.active_tab = ActiveTab::ReadMe;
        cx.notify();
    }

    fn on_quit(&mut self, _: &Quit, _window: &mut Window, cx: &mut Context<Self>) {
        cx.quit();
    }

    // --- View builders ---

    fn render_titlebar(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let elevated = self.privilege_status.is_elevated();

        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(42.0))
            .bg(theme.bg_titlebar)
            .border_b_1()
            .border_color(theme.border_subtle)
            .child(
                // Draggable title region (extends edge-to-edge on left & top up to the header controls)
                div()
                    .id("titlebar-drag")
                    .window_control_area(WindowControlArea::Drag)
                    .flex()
                    .items_center()
                    .gap_2()
                    .flex_1()
                    .h_full()
                    .pl_3()
                    .pr_2()
                    .child(
                        img(self.app_icon.clone())
                            .w(px(22.0))
                            .h(px(22.0))
                            .rounded(px(5.0)),
                    )
                    .child(
                        div()
                            .flex()
                            .items_baseline()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child("Priority Setter"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child("Windows IFEO"),
                            ),
                    )
                    .child(if elevated {
                        badge("Admin", theme.success, theme.success_soft)
                    } else {
                        badge("Read-Only", theme.warning, theme.warning_soft)
                    }),
            )
            .child(
                // Interactive header controls (outside drag area)
                div()
                    .flex()
                    .items_center()
                    .gap_1()
                    .pr_3()
                    .child(
                        div()
                            .id("btn-theme-wheel")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.0))
                            .h(px(28.0))
                            .rounded(px(6.0))
                            .bg(if self.theme_menu_open {
                                theme.bg_elevated
                            } else {
                                gpui::transparent_black()
                            })
                            .border_1()
                            .border_color(if self.theme_menu_open {
                                theme.border_focus
                            } else {
                                gpui::transparent_black()
                            })
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.bg_surface_hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.theme_menu_open = !this.theme_menu_open;
                                cx.notify();
                            }))
                            .child(color_palette_wheel_icon(theme)),
                    )
                    .child(button(
                        "btn-refresh",
                        "Sync",
                        ButtonVariant::Ghost,
                        false,
                        theme,
                        cx.listener(|this, _, window, cx| this.on_refresh(&Refresh, window, cx)),
                    ))
                    .child(button(
                        "btn-readme",
                        "Read Me",
                        if self.active_tab == ActiveTab::ReadMe {
                            ButtonVariant::Secondary
                        } else {
                            ButtonVariant::Ghost
                        },
                        false,
                        theme,
                        cx.listener(|this, _, _, cx| {
                            this.active_tab = if this.active_tab == ActiveTab::ReadMe {
                                ActiveTab::Rules
                            } else {
                                ActiveTab::ReadMe
                            };
                            cx.notify();
                        }),
                    ))
                    .child(
                        div()
                            .w(px(1.0))
                            .h(px(16.0))
                            .mx(px(2.0))
                            .bg(theme.border_subtle),
                    )
                    .child(
                        div()
                            .id("win-min")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.0))
                            .h(px(26.0))
                            .rounded(px(5.0))
                            .text_xs()
                            .text_color(theme.text_secondary)
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.bg_surface_hover).text_color(theme.text_primary))
                            .on_click(|_, window, _| window.minimize_window())
                            .child("─"),
                    )
                    .child(
                        div()
                            .id("win-close")
                            .flex()
                            .items_center()
                            .justify_center()
                            .w(px(28.0))
                            .h(px(26.0))
                            .rounded(px(5.0))
                            .text_xs()
                            .text_color(theme.text_secondary)
                            .cursor_pointer()
                            .hover(|s| s.bg(theme.danger_hover).text_color(theme.accent_text))
                            .on_click(|_, window, cx| {
                                window.remove_window();
                                cx.quit();
                            })
                            .child("✕"),
                    ),
            )
    }

    fn render_elevation_banner(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_3()
            .px_3()
            .py(px(8.0))
            .rounded(px(8.0))
            .bg(theme.warning_soft)
            .border_1()
            .border_color(theme.warning)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(1.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.warning)
                            .child("Administrator privileges required to modify HKLM"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_secondary)
                            .child("You can browse rules and processes now, or elevate to apply changes."),
                    ),
            )
            .child(button(
                "btn-elevate",
                "Elevate",
                ButtonVariant::Primary,
                false,
                theme,
                cx.listener(|this, _, window, cx| this.request_elevation(window, cx)),
            ))
    }

    fn render_quick_add_card(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let selected = self.selected_priority;
        let elevated = self.privilege_status.is_elevated();

        card(theme)
            .p_3()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_secondary)
                            .child("QUICK APPLY · IFEO PERFOPTIONS"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(format!("DWORD {}", selected.to_dword())),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(div().flex_1().child(self.exe_input.clone()))
                    .child(button(
                        "btn-browse-exe",
                        if self.is_browsing {
                            "Browsing..."
                        } else {
                            "Browse..."
                        },
                        ButtonVariant::Secondary,
                        self.is_browsing,
                        theme,
                        cx.listener(|this, _, window, cx| this.browse_executable(window, cx)),
                    ))
                    .child(button(
                        "btn-quick-apply",
                        "Apply",
                        ButtonVariant::Primary,
                        !elevated,
                        theme,
                        cx.listener(|this, _, _, cx| {
                            let raw = this.exe_input.read(cx).text().to_string();
                            this.apply_from_input(raw, cx);
                        }),
                    )),
            )
            .child(
                // Segmented Priority Selector (High -> Above Normal -> Normal -> Below Normal -> Low)
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.0))
                    .children(CpuPriorityClass::SELECTABLE_LEVELS.into_iter().map(|level| {
                        let is_selected = level == selected;
                        let (fg, soft_bg) = theme.priority_colors(level);
                        div()
                            .id(SharedString::from(format!("seg-{}", level.to_dword())))
                            .flex_1()
                            .flex()
                            .items_center()
                            .justify_center()
                            .h(px(28.0))
                            .px(px(4.0))
                            .rounded(px(6.0))
                            .border_1()
                            .border_color(if is_selected { fg } else { theme.border_subtle })
                            .bg(if is_selected {
                                soft_bg
                            } else {
                                theme.bg_elevated
                            })
                            .text_xs()
                            .whitespace_nowrap()
                            .font_weight(if is_selected {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(if is_selected { fg } else { theme.text_secondary })
                            .cursor_pointer()
                            .hover(|s| {
                                if is_selected {
                                    s
                                } else {
                                    s.bg(theme.bg_surface_hover).text_color(theme.text_primary)
                                }
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.selected_priority = level;
                                cx.notify();
                            }))
                            .child(level.label())
                    })),
            )
    }

    fn render_tabs(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = [
            (ActiveTab::Rules, format!("Active Rules ({})", self.rules.len())),
            (
                ActiveTab::Processes,
                format!("Processes ({})", self.processes.len()),
            ),
        ];

        div()
            .flex()
            .items_center()
            .gap(px(6.0))
            .p(px(4.0))
            .rounded(px(8.0))
            .bg(theme.bg_surface)
            .border_1()
            .border_color(theme.border_subtle)
            .children(tabs.into_iter().map(|(tab, label)| {
                let active = self.active_tab == tab;
                div()
                    .id(SharedString::from(format!("tab-{tab:?}")))
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .h(px(28.0))
                    .rounded(px(6.0))
                    .bg(if active {
                        theme.bg_elevated
                    } else {
                        gpui::transparent_black()
                    })
                    .border_1()
                    .border_color(if active {
                        theme.border_strong
                    } else {
                        gpui::transparent_black()
                    })
                    .text_xs()
                    .font_weight(if active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(if active {
                        theme.text_primary
                    } else {
                        theme.text_muted
                    })
                    .cursor_pointer()
                    .hover(|s| {
                        if active {
                            s
                        } else {
                            s.text_color(theme.text_secondary)
                        }
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.active_tab = tab;
                        cx.notify();
                    }))
                    .child(label)
            }))
    }

    fn render_rules_tab(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let elevated = self.privilege_status.is_elevated();
        let filtered: Vec<&PriorityRule> = self
            .rules
            .iter()
            .filter(|r| {
                self.filter_query.is_empty()
                    || r.executable
                        .as_str()
                        .to_ascii_lowercase()
                        .contains(&self.filter_query)
            })
            .collect();

        if filtered.is_empty() {
            return div()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .py(px(44.0))
                .gap_2()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .child(if self.rules.is_empty() {
                            "No IFEO CPU priority rules configured"
                        } else {
                            "No matching rules"
                        }),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child("Add an executable above or pick from Processes."),
                )
                .into_any_element();
        }

        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .children(filtered.into_iter().enumerate().map(|(idx, rule)| {
                let exe = rule.executable.clone();
                let current_level = rule.priority;
                let exe_for_remove = exe.clone();

                div()
                    .id(SharedString::from(format!("rule-row-{idx}")))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .px_3()
                    .py(px(9.0))
                    .rounded(px(8.0))
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .hover(|s| s.bg(theme.bg_surface_hover))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .flex_1()
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.text_primary)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(exe.as_str().to_string()),
                                    )
                                    .child(priority_badge(current_level, theme)),
                            )
                            .child(
                                div()
                                    .id(SharedString::from(format!("rule-{idx}-rm")))
                                    .px(px(8.0))
                                    .py(px(3.0))
                                    .rounded(px(5.0))
                                    .bg(theme.danger_soft)
                                    .text_xs()
                                    .text_color(theme.danger)
                                    .when(!elevated, |el| el.opacity(0.45))
                                    .when(elevated, |el| {
                                        el.cursor_pointer()
                                            .hover(|s| {
                                                s.bg(theme.danger_hover)
                                                    .text_color(theme.accent_text)
                                            })
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_priority(&exe_for_remove, cx);
                                            }))
                                    })
                                    .child("Remove"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .children(CpuPriorityClass::SELECTABLE_LEVELS.into_iter().map(|level| {
                                let is_active = level == current_level;
                                let exe_for_click = exe.clone();
                                let (fg, soft_bg) = theme.priority_colors(level);
                                div()
                                    .id(SharedString::from(format!(
                                        "rule-{idx}-p-{}",
                                        level.to_dword()
                                    )))
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .py(px(3.0))
                                    .px(px(4.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(if is_active {
                                        fg
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .bg(if is_active {
                                        soft_bg
                                    } else {
                                        theme.bg_elevated
                                    })
                                    .text_xs()
                                    .whitespace_nowrap()
                                    .font_weight(if is_active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if is_active { fg } else { theme.text_muted })
                                    .when(!elevated, |el| el.opacity(0.45))
                                    .when(elevated && !is_active, |el| {
                                        el.cursor_pointer()
                                            .hover(|s| s.bg(soft_bg).text_color(fg))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.apply_priority(&exe_for_click, level, cx);
                                            }))
                                    })
                                    .child(level.label())
                            })),
                    )
            }))
            .into_any_element()
    }

    fn render_processes_tab(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let elevated = self.privilege_status.is_elevated();
        let filtered: Vec<&RunningProcess> = self
            .processes
            .iter()
            .filter(|p| {
                self.filter_query.is_empty()
                    || p.executable
                        .as_str()
                        .to_ascii_lowercase()
                        .contains(&self.filter_query)
            })
            .collect();

        if filtered.is_empty() {
            return div()
                .flex()
                .items_center()
                .justify_center()
                .py(px(44.0))
                .text_xs()
                .text_color(theme.text_muted)
                .child("No matching running processes.")
                .into_any_element();
        }

        div()
            .flex()
            .flex_col()
            .gap(px(5.0))
            .children(filtered.into_iter().enumerate().map(|(idx, proc)| {
                let exe = proc.executable.clone();
                let existing = self
                    .rule_lookup
                    .get(&exe.as_str().to_ascii_lowercase())
                    .copied();

                div()
                    .id(SharedString::from(format!("proc-row-{idx}")))
                    .flex()
                    .flex_col()
                    .gap(px(7.0))
                    .px_3()
                    .py(px(8.0))
                    .rounded(px(8.0))
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .hover(|s| s.bg(theme.bg_surface_hover))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .flex_1()
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .text_sm()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.text_primary)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(exe.as_str().to_string()),
                                    )
                                    .when(proc.instance_count > 1, |el| {
                                        el.child(badge(
                                            format!("×{}", proc.instance_count),
                                            theme.text_muted,
                                            theme.bg_elevated,
                                        ))
                                    }),
                            )
                            .when_some(existing, |el, lvl| el.child(priority_badge(lvl, theme))),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .children(CpuPriorityClass::SELECTABLE_LEVELS.into_iter().map(|level| {
                                let is_active = existing == Some(level);
                                let exe_for_click = exe.clone();
                                let (fg, soft_bg) = theme.priority_colors(level);
                                div()
                                    .id(SharedString::from(format!(
                                        "proc-{idx}-p-{}",
                                        level.to_dword()
                                    )))
                                    .flex_1()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .py(px(3.0))
                                    .px(px(4.0))
                                    .rounded(px(5.0))
                                    .border_1()
                                    .border_color(if is_active {
                                        fg
                                    } else {
                                        gpui::transparent_black()
                                    })
                                    .bg(if is_active {
                                        soft_bg
                                    } else {
                                        theme.bg_elevated
                                    })
                                    .text_xs()
                                    .whitespace_nowrap()
                                    .font_weight(if is_active {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if is_active { fg } else { theme.text_muted })
                                    .when(!elevated, |el| el.opacity(0.45))
                                    .when(elevated && !is_active, |el| {
                                        el.cursor_pointer()
                                            .hover(|s| s.bg(soft_bg).text_color(fg))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.apply_priority(&exe_for_click, level, cx);
                                            }))
                                    })
                                    .child(level.label())
                            })),
                    )
            }))
            .into_any_element()
    }

    fn render_read_me_tab(&self, theme: &Theme) -> impl IntoElement {
        card(theme)
            .p_4()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child("Read Me"),
            )
            .child(
                div()
                    .text_sm()
                    .text_color(theme.text_secondary)
                    .child("Some games also require you adding the launcher for it as well when setting the priority. A good example of that would be cod. You need to set cod.exe and Call of Duty Launcher.exe to the same priority for it to take effect."),
            )
    }

    fn render_theme_popover(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let active_flavor = theme.flavor;

        div()
            .id("theme-popover-backdrop")
            .absolute()
            .inset_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.theme_menu_open = false;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id("theme-popover-card")
                    .absolute()
                    .top(px(44.0))
                    .right(px(96.0))
                    .w(px(214.0))
                    .p(px(6.0))
                    .rounded(px(10.0))
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(theme.border_strong)
                    .shadow_lg()
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(
                        div()
                            .px(px(8.0))
                            .py(px(4.0))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_muted)
                            .child("CATPPUCCIN"),
                    )
                    .children(CatppuccinFlavor::ALL.into_iter().map(|flavor| {
                        let is_active = flavor == active_flavor;
                        let swatches = flavor.swatches();
                        div()
                            .id(SharedString::from(format!("theme-opt-{flavor:?}")))
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .px(px(8.0))
                            .py(px(6.0))
                            .rounded(px(6.0))
                            .bg(if is_active {
                                theme.accent_soft
                            } else {
                                gpui::transparent_black()
                            })
                            .border_1()
                            .border_color(if is_active {
                                theme.accent
                            } else {
                                gpui::transparent_black()
                            })
                            .cursor_pointer()
                            .hover(|s| {
                                if is_active {
                                    s
                                } else {
                                    s.bg(theme.bg_surface_hover)
                                }
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.select_theme(flavor, cx);
                            }))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        // 4-dot mini swatch preview
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(3.0))
                                            .children(swatches.into_iter().map(|color| {
                                                div()
                                                    .w(px(8.0))
                                                    .h(px(8.0))
                                                    .rounded(px(999.0))
                                                    .bg(color)
                                                    .border_1()
                                                    .border_color(theme.border_subtle)
                                            })),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(if is_active {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .text_color(if is_active {
                                                        theme.accent
                                                    } else {
                                                        theme.text_primary
                                                    })
                                                    .child(flavor.label()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .text_color(theme.text_muted)
                                                    .child(flavor.subtitle()),
                                            ),
                                    ),
                            )
                            .when(is_active, |el| {
                                el.child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.accent)
                                        .child("✓"),
                                )
                            })
                    })),
            )
    }

    fn render_footer(&self, theme: &Theme) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_between()
            .h(px(28.0))
            .px_3()
            .bg(theme.bg_titlebar)
            .border_t_1()
            .border_color(theme.border_subtle)
            .text_xs()
            .text_color(theme.text_muted)
            .child("Ctrl+O Browse · Ctrl+K Input · Ctrl+R Sync · Ctrl+T Theme")
            .child(format!(
                "HKLM\\...\\IFEO · {} active",
                self.rules.len()
            ))
    }
}

impl Render for PrioritySetterWorkspace {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.global::<Theme>().clone();
        let show_filter = matches!(self.active_tab, ActiveTab::Rules | ActiveTab::Processes);

        div()
            .relative()
            .key_context("PrioritySetterWorkspace")
            .on_action(cx.listener(Self::on_refresh))
            .on_action(cx.listener(Self::on_toggle_theme))
            .on_action(cx.listener(Self::on_focus_input))
            .on_action(cx.listener(Self::on_browse_executable))
            .on_action(cx.listener(Self::on_switch_rules))
            .on_action(cx.listener(Self::on_switch_processes))
            .on_action(cx.listener(Self::on_switch_read_me))
            .on_action(cx.listener(Self::on_quit))
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.bg_window)
            .text_color(theme.text_primary)
            .child(self.render_titlebar(&theme, cx))
            .child(
                // Main body (track_focus lives here—not on the outer root—so clicking the
                // titlebar never triggers GPUI's focus-transfer prevent_default() and blocks
                // Windows DefWindowProcW from handling WM_NCLBUTTONDOWN / HTCAPTION drag)
                div()
                    .track_focus(&self.focus_handle)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .gap(px(10.0))
                    .when(!self.privilege_status.is_elevated(), |el| {
                        el.child(self.render_elevation_banner(&theme, cx))
                    })
                    .child(self.render_quick_add_card(&theme, cx))
                    .child(self.render_tabs(&theme, cx))
                    .when(show_filter, |el| el.child(self.filter_input.clone()))
                    .child(
                        div()
                            .id("workspace-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .pr(px(2.0))
                            .child(match self.active_tab {
                                ActiveTab::Rules => self.render_rules_tab(&theme, cx).into_any_element(),
                                ActiveTab::Processes => {
                                    self.render_processes_tab(&theme, cx).into_any_element()
                                }
                                ActiveTab::ReadMe => {
                                    self.render_read_me_tab(&theme).into_any_element()
                                }
                            }),
                    )
                    .when_some(self.toast.clone(), |el, toast| {
                        el.child(toast_banner(
                            &toast,
                            &theme,
                            cx.listener(|this, _, _, cx| {
                                this.toast = None;
                                cx.notify();
                            }),
                        ))
                    }),
            )
            .child(self.render_footer(&theme))
            .when(self.theme_menu_open, |el| {
                el.child(self.render_theme_popover(&theme, cx))
            })
    }
}
