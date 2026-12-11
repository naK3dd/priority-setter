pub mod error;
pub mod executable;
pub mod model;
pub mod ports;
pub mod presets;
pub mod priority;

pub use error::{CoreError, CoreResult};
pub use executable::ExecutableName;
pub use model::{PresetEntry, PriorityRule, PrivilegeStatus, RunningProcess};
pub use ports::{
    FilePicker, InMemoryPriorityStore, PriorityStore, PrivilegeController, ProcessInspector,
};
pub use presets::builtin_presets;
pub use priority::CpuPriorityClass;
