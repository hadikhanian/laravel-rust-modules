use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use tempfile::NamedTempFile;

use crate::error::{Error, Result};
use crate::metadata::ModuleMetadata;

type Statuses = BTreeMap<String, bool>;

/// Validated module inventory and its current activation state.
///
/// Clones share the same activation snapshot and status-file path. Changing
/// state updates every clone after the file has been written successfully.
#[derive(Debug, Clone)]
pub struct ModuleRegistry {
    path: Arc<PathBuf>,
    modules: Arc<Vec<ModuleMetadata>>,
    index: Arc<HashMap<String, usize>>,
    statuses: Arc<RwLock<Statuses>>,
}

impl ModuleRegistry {
    /// Load a status file and validate a compiled module inventory.
    ///
    /// A missing status file disables every module. A malformed file or an
    /// enabled entry without a matching module is an error.
    pub fn load(
        path: impl AsRef<Path>,
        modules: impl IntoIterator<Item = ModuleMetadata>,
    ) -> Result<Self> {
        let path = path.as_ref().to_owned();
        let mut modules: Vec<_> = modules.into_iter().collect();
        let mut seen = std::collections::HashSet::with_capacity(modules.len());

        for module in &modules {
            if !module.is_valid_name() {
                return Err(Error::InvalidModuleName {
                    name: module.name(),
                });
            }

            if !seen.insert(module.normalized()) {
                return Err(Error::DuplicateModule {
                    name: module.name(),
                });
            }
        }

        modules.sort_by_key(|module| module.priority());
        let index: HashMap<_, _> = modules
            .iter()
            .enumerate()
            .map(|(position, module)| (module.normalized(), position))
            .collect();
        let statuses = read_statuses(&path)?;
        validate_enabled_entries(&statuses, &index)?;

        Ok(Self {
            path: Arc::new(path),
            modules: Arc::new(modules),
            index: Arc::new(index),
            statuses: Arc::new(RwLock::new(statuses)),
        })
    }

    /// Path of the backing status file.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Every compiled module, ordered by priority.
    pub fn modules(&self) -> impl ExactSizeIterator<Item = &ModuleMetadata> {
        self.modules.iter()
    }

    /// Modules currently enabled, ordered by priority.
    #[must_use]
    pub fn enabled(&self) -> Vec<ModuleMetadata> {
        let statuses = self.read_statuses();

        self.modules
            .iter()
            .copied()
            .filter(|module| status_for(&statuses, module.name()))
            .collect()
    }

    /// Canonical names of enabled modules, ordered by priority.
    #[must_use]
    pub fn enabled_names(&self) -> Vec<&'static str> {
        self.enabled()
            .into_iter()
            .map(|module| module.name())
            .collect()
    }

    /// Whether a compiled module is enabled.
    ///
    /// Unknown names return `false`.
    #[must_use]
    pub fn is_enabled(&self, name: &str) -> bool {
        let normalized = name.to_ascii_lowercase();

        self.index
            .get(&normalized)
            .map(|position| status_for(&self.read_statuses(), self.modules[*position].name()))
            .unwrap_or(false)
    }

    /// A snapshot of every persisted status entry, including unrelated keys.
    #[must_use]
    pub fn statuses_snapshot(&self) -> Statuses {
        self.read_statuses().clone()
    }

    /// Enable or disable a compiled module and atomically persist the state.
    ///
    /// The file is re-read before the write so unrelated external changes are
    /// preserved. Invalid external JSON or a newly introduced unknown enabled
    /// module aborts the operation without modifying the file.
    pub fn set_enabled(&self, name: &str, enabled: bool) -> Result<()> {
        let position = self
            .index
            .get(&name.to_ascii_lowercase())
            .copied()
            .ok_or_else(|| Error::UnknownModule {
                name: name.to_owned(),
            })?;
        let canonical = self.modules[position].name();
        let mut statuses = read_statuses(&self.path)?;

        validate_enabled_entries(&statuses, &self.index)?;
        statuses.retain(|key, _| !key.eq_ignore_ascii_case(canonical));
        statuses.insert(canonical.to_owned(), enabled);

        write_statuses(&self.path, &statuses)?;
        *self.write_statuses() = statuses;

        Ok(())
    }

    fn read_statuses(&self) -> RwLockReadGuard<'_, Statuses> {
        self.statuses.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn write_statuses(&self) -> RwLockWriteGuard<'_, Statuses> {
        self.statuses
            .write()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

fn read_statuses(path: &Path) -> Result<Statuses> {
    match fs::read_to_string(path) {
        Ok(contents) => {
            serde_json::from_str(&contents).map_err(|source| Error::InvalidStatusJson {
                path: path.to_owned(),
                source,
            })
        }
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => Ok(Statuses::new()),
        Err(source) => Err(Error::ReadStatusFile {
            path: path.to_owned(),
            source,
        }),
    }
}

fn validate_enabled_entries(statuses: &Statuses, index: &HashMap<String, usize>) -> Result<()> {
    for (name, enabled) in statuses {
        if *enabled && !index.contains_key(&name.to_ascii_lowercase()) {
            return Err(Error::UnknownEnabledModule { name: name.clone() });
        }
    }

    Ok(())
}

fn status_for(statuses: &Statuses, name: &str) -> bool {
    statuses
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .is_some_and(|(_, enabled)| *enabled)
}

fn write_statuses(path: &Path, statuses: &Statuses) -> Result<()> {
    let mut contents = serde_json::to_string_pretty(statuses)
        .map_err(|source| Error::SerializeStatus { source })?;
    contents.push('\n');

    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let mut temporary = NamedTempFile::new_in(parent).map_err(|source| Error::WriteStatusFile {
        path: path.to_owned(),
        source,
    })?;

    if let Ok(metadata) = fs::metadata(path) {
        temporary
            .as_file()
            .set_permissions(metadata.permissions())
            .map_err(|source| Error::WriteStatusFile {
                path: path.to_owned(),
                source,
            })?;
    }

    temporary
        .write_all(contents.as_bytes())
        .and_then(|()| temporary.flush())
        .map_err(|source| Error::WriteStatusFile {
            path: path.to_owned(),
            source,
        })?;
    temporary
        .persist(path)
        .map_err(|error| Error::WriteStatusFile {
            path: path.to_owned(),
            source: error.error,
        })?;

    Ok(())
}
