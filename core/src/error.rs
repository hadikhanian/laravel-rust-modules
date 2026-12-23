use std::io;
use std::path::PathBuf;

use thiserror::Error;

/// Errors produced while loading, validating, or persisting module state.
#[derive(Debug, Error)]
pub enum Error {
    /// A module name is empty, too long, or contains unsupported characters.
    #[error(
        "invalid module name `{name}`: names must be 1-64 ASCII letters, digits, `-`, `_`, or `.`"
    )]
    InvalidModuleName { name: &'static str },

    /// Two module definitions resolve to the same case-insensitive name.
    #[error("duplicate module name `{name}`")]
    DuplicateModule { name: &'static str },

    /// The status file enables a module absent from the compiled inventory.
    #[error("unknown enabled module `{name}`")]
    UnknownEnabledModule { name: String },

    /// The caller tried to change a module absent from the compiled inventory.
    #[error("unknown module `{name}`")]
    UnknownModule { name: String },

    /// The status file could not be read.
    #[error("failed to read module status file `{path}`: {source}")]
    ReadStatusFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// The status file is not a JSON object whose values are booleans.
    #[error("invalid module status file `{path}`: {source}")]
    InvalidStatusJson {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },

    /// The status map could not be serialized.
    #[error("failed to serialize module statuses: {source}")]
    SerializeStatus {
        #[source]
        source: serde_json::Error,
    },

    /// The replacement status file could not be written or persisted.
    #[error("failed to write module status file `{path}`: {source}")]
    WriteStatusFile {
        path: PathBuf,
        #[source]
        source: io::Error,
    },

    /// A module requires a module that is not compiled into the application.
    #[error("module `{module}` requires `{required}`, which is not compiled into this application")]
    UnknownRequirement {
        module: &'static str,
        required: &'static str,
    },

    /// Module requirements form a cycle, so no module in it can ever start.
    #[error("module requirements form a cycle: {cycle}")]
    RequirementCycle { cycle: String },

    /// A module is enabled while one of its requirements is disabled.
    #[error("module `{module}` requires `{required}`, which is disabled")]
    UnmetRequirement {
        module: &'static str,
        required: &'static str,
    },

    /// An enabled module requires this module, so it cannot be disabled.
    #[error("module `{module}` is required by enabled module `{required_by}`")]
    RequiredByEnabledModule {
        module: &'static str,
        required_by: &'static str,
    },
}

/// Result type for this crate.
pub type Result<T> = std::result::Result<T, Error>;
