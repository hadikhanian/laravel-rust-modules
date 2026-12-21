/// Compile-time metadata for one module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModuleMetadata {
    name: &'static str,
    priority: i32,
}

impl ModuleMetadata {
    /// Create metadata with a stable name and registration priority.
    ///
    /// Lower priorities register first. The name is validated when a
    /// [`ModuleRegistry`](crate::ModuleRegistry) is loaded.
    #[must_use]
    pub const fn new(name: &'static str, priority: i32) -> Self {
        Self { name, priority }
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

    pub(crate) fn is_valid_name(&self) -> bool {
        let bytes = self.name.as_bytes();

        !bytes.is_empty()
            && bytes.len() <= 64
            && bytes
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.'))
    }

    pub(crate) fn normalized(&self) -> String {
        self.name.to_ascii_lowercase()
    }
}
