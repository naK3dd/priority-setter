#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod services;
mod workspace;

use crate::services::AppServices;
use crate::workspace::PrioritySetterWorkspace;
use gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, px, size,
};
use priority_ui::{CatppuccinFlavor, Theme};
use priority_win32::{
    WindowsFilePicker, WindowsPrivilegeController, WindowsProcessInspector, WindowsRegistryStore,
};
use std::sync::Arc;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

fn main() {
    init_tracing();
    info!("Launching Priority Setter (GPUI)");

    let services = AppServices {
        store: Arc::new(WindowsRegistryStore::new()),
        processes: Arc::new(WindowsProcessInspector::new()),
        privilege: Arc::new(WindowsPrivilegeController::new()),
        file_picker: Arc::new(WindowsFilePicker::new()),
    };

    // Automatically prompt for UAC elevation at launch if not already elevated.
    // Falls back gracefully to Read-Only mode if UAC is cancelled or --no-elevate is passed.
    let no_elevate = std::env::args().any(|arg| arg == "--no-elevate");
    let mut elevation_declined = false;
    if !services.privilege.status().is_elevated() && !no_elevate {
        info!("Not running elevated; prompting for UAC elevation at launch");
        match services.privilege.relaunch_elevated() {
            Ok(()) => {
                info!("Elevated instance launched; exiting standard-user process");
                return;
            }
            Err(err) => {
                warn!(error = %err, "Automatic UAC elevation cancelled or unavailable; continuing in read-only mode");
                elevation_declined = true;
            }
        }
    }

    Application::new().run(move |cx: &mut App| {
        cx.set_global(Theme::for_flavor(CatppuccinFlavor::Mocha));
        actions::register_keybindings(cx);

        let window_bounds = Bounds::centered(None, size(px(590.0), px(500.0)), cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(window_bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some("Priority Setter".into()),
                appears_transparent: true,
                traffic_light_position: None,
            }),
            window_background: WindowBackgroundAppearance::Opaque,
            is_movable: true,
            is_resizable: true,
            is_minimizable: true,
            focus: true,
            show: true,
            ..Default::default()
        };

        let services_clone = services.clone();
        if let Err(err) = cx.open_window(options, move |window, cx| {
            cx.new(|cx| PrioritySetterWorkspace::new(services_clone, elevation_declined, window, cx))
        }) {
            tracing::error!(error = %err, "Failed to open GPUI window");
        }

        cx.activate(true);
    });
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new("priority_setter=info,priority_win32=info,warn")
    });

    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .try_init();
}
