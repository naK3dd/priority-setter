use priority_core::{FilePicker, PriorityStore, PrivilegeController, ProcessInspector};
use std::sync::Arc;

/// Dependency-injected service container for the GPUI workspace.
#[derive(Clone)]
pub struct AppServices {
    pub store: Arc<dyn PriorityStore>,
    pub processes: Arc<dyn ProcessInspector>,
    pub privilege: Arc<dyn PrivilegeController>,
    pub file_picker: Arc<dyn FilePicker>,
}
