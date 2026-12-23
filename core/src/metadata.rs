/// Compile-time metadata for one module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleMetadata {
    name: &'static str,
    priority: i32,
    requires: &'static [&'static str],
}

impl ModuleMetadata {
    /// Create metadata with a stable name and registration priority.
    ///
    /// Lower priorities register first. The name is validated when a
    /// [`ModuleMetadata`] is loaded into a [`ModuleRegistry`](crate::ModuleRegistry).
    #[must_use]
    pub const fn new(name: &'static str, priority: i32) -> Self {
        Self {
            name,
            priority,
            requires: &[],
        }
    }

    /// Declare modules that must be compiled and enabled for this one to run.
    ///
    /// Names are matched case-insensitively against the compiled inventory.
    #[must_use]
    pub const fn with_requires(mut self, requires: &'static [&'static str]) -> Self {
        self.requires = requires;
        self
    }

    /// The canonical module name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// The registration priority. Lower values register first.
    #[must_use]
    pub const fn priority(&self) -> i32 {
        self.priority
    }

    /// Modules this module requires, as declared.
    #[must_use]
    pub const fn requires(&self) -> &'static [&'static str] {
        self.requires
    }

    pub(crate) fn is_valid_name(&self) -> bool {
        is_valid_name(self.name)
    }

    pub(crate) fn normalized(&self) -> String {
        self.name.to_ascii_lowercase()
    }
}

pub(crate) fn is_valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();

    !bytes.is_empty()
        && bytes.len() <= 64
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
}
