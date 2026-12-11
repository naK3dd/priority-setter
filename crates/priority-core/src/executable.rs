use crate::error::{CoreError, CoreResult};
use serde::{Deserialize, Serialize};
use std::fmt;

/// A validated Windows executable filename suitable for use as an IFEO registry subkey
/// (e.g. `cod.exe`, `Call of Duty Launcher.exe`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ExecutableName(String);

impl ExecutableName {
    /// Normalizes and validates user input into a safe `.exe` filename.
    ///
    /// - Trims whitespace and surrounding quotes.
    /// - If a full path is pasted (e.g. `C:\Games\cod.exe`), extracts the basename.
    /// - Automatically appends `.exe` if omitted.
    /// - Rejects empty strings, path traversal, or illegal Windows filename characters.
    pub fn parse(raw: &str) -> CoreResult<Self> {
        let trimmed = raw.trim().trim_matches('"').trim();
        if trimmed.is_empty() {
            return Err(CoreError::InvalidExecutableName {
                input: raw.to_string(),
                reason: "name cannot be empty",
            });
        }

        // Extract basename if a full path was pasted
        let candidate = trimmed
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(trimmed)
            .trim();

        if candidate.is_empty() || candidate == "." || candidate == ".." {
            return Err(CoreError::InvalidExecutableName {
                input: raw.to_string(),
                reason: "must be a valid executable filename",
            });
        }

        const FORBIDDEN: [char; 9] = ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];
        if candidate
            .chars()
            .any(|c| c.is_control() || FORBIDDEN.contains(&c))
        {
            return Err(CoreError::InvalidExecutableName {
                input: raw.to_string(),
                reason: "contains characters forbidden in Windows filenames",
            });
        }

        if candidate.len() > 255 {
            return Err(CoreError::InvalidExecutableName {
                input: raw.to_string(),
                reason: "exceeds maximum Windows filename length (255)",
            });
        }

        let normalized = if candidate.to_ascii_lowercase().ends_with(".exe") {
            candidate.to_string()
        } else {
            format!("{candidate}.exe")
        };

        // Ensure there's an actual stem before `.exe`
        if normalized.len() <= 4 {
            return Err(CoreError::InvalidExecutableName {
                input: raw.to_string(),
                reason: "missing executable name before .exe",
            });
        }

        Ok(Self(normalized))
    }

    /// Creates an `ExecutableName` directly from an already-enumerated registry subkey name.
    pub fn from_registry_key(name: impl Into<String>) -> Self {
        Self(name.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn eq_ignore_ascii_case(&self, other: &str) -> bool {
        self.0.eq_ignore_ascii_case(other)
    }
}

impl fmt::Display for ExecutableName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AsRef<str> for ExecutableName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_valid_names_and_paths() {
        assert_eq!(ExecutableName::parse("cod").unwrap().as_str(), "cod.exe");
        assert_eq!(
            ExecutableName::parse("  cod.exe  ").unwrap().as_str(),
            "cod.exe"
        );
        assert_eq!(
            ExecutableName::parse(r#""C:\Program Files\Call of Duty\Call of Duty Launcher.exe""#)
                .unwrap()
                .as_str(),
            "Call of Duty Launcher.exe"
        );
    }

    #[test]
    fn rejects_invalid_names() {
        assert!(ExecutableName::parse("").is_err());
        assert!(ExecutableName::parse("   ").is_err());
        assert!(ExecutableName::parse(".exe").is_err());
        assert!(ExecutableName::parse("game*.exe").is_err());
        assert!(ExecutableName::parse("..").is_err());
    }
}
