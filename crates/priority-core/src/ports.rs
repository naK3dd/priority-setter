use crate::{
    CoreError, CoreResult, CpuPriorityClass, ExecutableName, PriorityRule, PrivilegeStatus,
    RunningProcess,
};
use std::sync::Mutex;

/// Persistence boundary for Windows IFEO CPU Priority rules.
pub trait PriorityStore: Send + Sync {
    /// Lists all executables that currently have a `PerfOptions\CpuPriorityClass` value configured.
    fn list_rules(&self) -> CoreResult<Vec<PriorityRule>>;

    /// Sets or updates `PerfOptions\CpuPriorityClass` for the given executable.
    fn set_priority(&self, exe: &ExecutableName, priority: CpuPriorityClass) -> CoreResult<()>;

    /// Removes the `CpuPriorityClass` setting (and cleans up empty `PerfOptions` / IFEO subkeys safely).
    fn remove_priority(&self, exe: &ExecutableName) -> CoreResult<()>;
}

/// System inspection boundary for discovering currently running executables.
pub trait ProcessInspector: Send + Sync {
    fn list_running_processes(&self) -> CoreResult<Vec<RunningProcess>>;
}

/// Privilege inspection & UAC elevation boundary.
pub trait PrivilegeController: Send + Sync {
    fn status(&self) -> PrivilegeStatus;
    fn relaunch_elevated(&self) -> CoreResult<()>;
}

/// Native OS file picker boundary for choosing an `.exe` file from disk.
pub trait FilePicker: Send + Sync {
    /// Opens a native file dialog filtered to `.exe` files.
    /// Returns `Ok(Some(exe))` if a file was chosen, or `Ok(None)` if cancelled.
    fn pick_executable(&self) -> CoreResult<Option<ExecutableName>>;
}

/// Deterministic in-memory `PriorityStore` for unit tests and offline previews.
#[derive(Debug, Default)]
pub struct InMemoryPriorityStore {
    rules: Mutex<Vec<PriorityRule>>,
}

impl InMemoryPriorityStore {
    pub fn with_rules(rules: Vec<PriorityRule>) -> Self {
        Self {
            rules: Mutex::new(rules),
        }
    }
}

impl PriorityStore for InMemoryPriorityStore {
    fn list_rules(&self) -> CoreResult<Vec<PriorityRule>> {
        let mut items = self
            .rules
            .lock()
            .map_err(|_| CoreError::Registry("in-memory lock poisoned".into()))?
            .clone();
        items.sort_by(|a, b| {
            a.executable
                .as_str()
                .to_ascii_lowercase()
                .cmp(&b.executable.as_str().to_ascii_lowercase())
        });
        Ok(items)
    }

    fn set_priority(&self, exe: &ExecutableName, priority: CpuPriorityClass) -> CoreResult<()> {
        let mut guard = self
            .rules
            .lock()
            .map_err(|_| CoreError::Registry("in-memory lock poisoned".into()))?;
        if let Some(existing) = guard
            .iter_mut()
            .find(|r| r.executable.eq_ignore_ascii_case(exe.as_str()))
        {
            existing.priority = priority;
        } else {
            guard.push(PriorityRule {
                executable: exe.clone(),
                priority,
            });
        }
        Ok(())
    }

    fn remove_priority(&self, exe: &ExecutableName) -> CoreResult<()> {
        let mut guard = self
            .rules
            .lock()
            .map_err(|_| CoreError::Registry("in-memory lock poisoned".into()))?;
        let before = guard.len();
        guard.retain(|r| !r.executable.eq_ignore_ascii_case(exe.as_str()));
        if guard.len() == before {
            return Err(CoreError::NotFound(exe.to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn in_memory_store_crud_is_case_insensitive() {
        let store = InMemoryPriorityStore::default();
        let cod = ExecutableName::parse("cod.exe").unwrap();
        let cod_upper = ExecutableName::parse("COD.EXE").unwrap();

        store.set_priority(&cod, CpuPriorityClass::High).unwrap();
        assert_eq!(store.list_rules().unwrap().len(), 1);

        store
            .set_priority(&cod_upper, CpuPriorityClass::AboveNormal)
            .unwrap();
        let rules = store.list_rules().unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].priority, CpuPriorityClass::AboveNormal);

        store.remove_priority(&cod).unwrap();
        assert!(store.list_rules().unwrap().is_empty());
        assert!(matches!(
            store.remove_priority(&cod),
            Err(CoreError::NotFound(_))
        ));
    }
}
