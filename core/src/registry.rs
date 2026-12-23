use std::collections::{BTreeMap, HashMap, HashSet};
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
///
/// A registry loaded with [`ModuleRegistry::load`] persists state to a file. One
/// built with [`ModuleRegistry::in_memory`] keeps state in the process and
/// writes nothing.
#[derive(Debug, Clone)]
pub struct ModuleRegistry {
    path: Option<Arc<PathBuf>>,
    modules: Arc<Vec<ModuleMetadata>>,
    index: Arc<HashMap<String, usize>>,
    requires: Arc<Vec<Vec<usize>>>,
    statuses: Arc<RwLock<Statuses>>,
}

impl ModuleRegistry {
    /// Load a status file and validate a compiled module inventory.
    ///
    /// A missing status file disables every module. A malformed file, an
    /// enabled entry without a matching module, an unknown requirement, a
    /// requirement cycle, or an enabled module whose requirement is disabled is
    /// an error.
    pub fn load(
        path: impl AsRef<Path>,
        modules: impl IntoIterator<Item = ModuleMetadata>,
    ) -> Result<Self> {
        let path = path.as_ref().to_owned();
        let (modules, index, requires) = prepare(modules)?;
        let statuses = read_statuses(&path)?;
        validate_enabled_entries(&statuses, &index)?;
        validate_enabled_requirements(&statuses, &modules, &requires)?;

        Ok(Self {
            path: Some(Arc::new(path)),
            modules: Arc::new(modules),
            index: Arc::new(index),
            requires: Arc::new(requires),
            statuses: Arc::new(RwLock::new(statuses)),
        })
    }

    /// Build a registry that keeps state in memory, for tests and tooling.
    ///
    /// Only the named modules start enabled. No file is read, and
    /// [`set_enabled`](Self::set_enabled) never writes one.
    pub fn in_memory(
        modules: impl IntoIterator<Item = ModuleMetadata>,
        enabled: &[&str],
    ) -> Result<Self> {
        let (modules, index, requires) = prepare(modules)?;
        let mut statuses = Statuses::new();

        for name in enabled {
            let position = index
                .get(&name.to_ascii_lowercase())
                .copied()
                .ok_or_else(|| Error::UnknownEnabledModule {
                    name: (*name).to_owned(),
                })?;
            statuses.insert(modules[position].name().to_owned(), true);
        }

        validate_enabled_requirements(&statuses, &modules, &requires)?;

        Ok(Self {
            path: None,
            modules: Arc::new(modules),
            index: Arc::new(index),
            requires: Arc::new(requires),
            statuses: Arc::new(RwLock::new(statuses)),
        })
    }

    /// Path of the backing status file, or `None` for an in-memory registry.
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref().map(PathBuf::as_path)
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

    /// Canonical names of the modules an enabled module needs, ordered by priority.
    ///
    /// Unknown names return an empty list.
    #[must_use]
    pub fn requirements(&self, name: &str) -> Vec<&'static str> {
        self.index
            .get(&name.to_ascii_lowercase())
            .map(|position| {
                self.requires[*position]
                    .iter()
                    .map(|required| self.modules[*required].name())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// A snapshot of every persisted status entry, including unrelated keys.
    #[must_use]
    pub fn statuses_snapshot(&self) -> Statuses {
        self.read_statuses().clone()
    }

    /// Enable or disable a compiled module and, for a file-backed registry,
    /// atomically persist the state.
    ///
    /// The file is re-read before the write so unrelated external changes are
    /// preserved. Invalid external JSON, a newly introduced unknown enabled
    /// module, enabling a module whose requirement is disabled, or disabling a
    /// module that an enabled module requires aborts the operation without
    /// modifying the file.
    pub fn set_enabled(&self, name: &str, enabled: bool) -> Result<()> {
        let position = self
            .index
            .get(&name.to_ascii_lowercase())
            .copied()
            .ok_or_else(|| Error::UnknownModule {
                name: name.to_owned(),
            })?;
        let canonical = self.modules[position].name();
        let mut statuses = match &self.path {
            Some(path) => read_statuses(path)?,
            None => self.read_statuses().clone(),
        };

        validate_enabled_entries(&statuses, &self.index)?;

        if enabled {
            for required in &self.requires[position] {
                let required_name = self.modules[*required].name();

                if !status_for(&statuses, required_name) {
                    return Err(Error::UnmetRequirement {
                        module: canonical,
                        required: required_name,
                    });
                }
            }
        } else if let Some(requirer) = self.enabled_requirer(position, &statuses) {
            return Err(Error::RequiredByEnabledModule {
                module: canonical,
                required_by: requirer,
            });
        }

        statuses.retain(|key, _| !key.eq_ignore_ascii_case(canonical));
        statuses.insert(canonical.to_owned(), enabled);

        if let Some(path) = &self.path {
            write_statuses(path, &statuses)?;
        }

        *self.write_statuses() = statuses;

        Ok(())
    }

    fn enabled_requirer(&self, position: usize, statuses: &Statuses) -> Option<&'static str> {
        self.modules
            .iter()
            .enumerate()
            .filter(|(other, module)| *other != position && status_for(statuses, module.name()))
            .find(|(other, _)| self.requires[*other].contains(&position))
            .map(|(_, module)| module.name())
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

type Inventory = (Vec<ModuleMetadata>, HashMap<String, usize>, Vec<Vec<usize>>);

fn prepare(modules: impl IntoIterator<Item = ModuleMetadata>) -> Result<Inventory> {
    let mut modules: Vec<_> = modules.into_iter().collect();
    let mut seen = HashSet::with_capacity(modules.len());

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
    let requires = resolve_requirements(&modules, &index)?;

    if let Some(cycle) = find_cycle(&requires, &modules) {
        return Err(Error::RequirementCycle { cycle });
    }

    Ok((modules, index, requires))
}

fn resolve_requirements(
    modules: &[ModuleMetadata],
    index: &HashMap<String, usize>,
) -> Result<Vec<Vec<usize>>> {
    let mut resolved = Vec::with_capacity(modules.len());

    for module in modules {
        let mut edges = Vec::with_capacity(module.requires().len());

        for required in module.requires() {
            let position = index.get(&required.to_ascii_lowercase()).copied().ok_or(
                Error::UnknownRequirement {
                    module: module.name(),
                    required,
                },
            )?;

            if !edges.contains(&position) {
                edges.push(position);
            }
        }

        resolved.push(edges);
    }

    Ok(resolved)
}

pub(crate) fn find_cycle(requires: &[Vec<usize>], modules: &[ModuleMetadata]) -> Option<String> {
    #[derive(Clone, Copy, PartialEq)]
    enum Color {
        Unvisited,
        Visiting,
        Visited,
    }

    let mut colors = vec![Color::Unvisited; modules.len()];

    for start in 0..modules.len() {
        if colors[start] != Color::Unvisited {
            continue;
        }

        let mut stack = vec![(start, 0)];
        colors[start] = Color::Visiting;

        while let Some((node, next)) = stack.last_mut() {
            if *next == requires[*node].len() {
                colors[*node] = Color::Visited;
                stack.pop();

                continue;
            }

            let required = requires[*node][*next];
            *next += 1;

            match colors[required] {
                Color::Visited => {}
                Color::Visiting => {
                    let from = stack
                        .iter()
                        .position(|(position, _)| *position == required)
                        .unwrap_or(0);
                    let mut cycle: Vec<_> = stack[from..]
                        .iter()
                        .map(|(position, _)| modules[*position].name())
                        .collect();
                    cycle.push(modules[required].name());

                    return Some(cycle.join(" -> "));
                }
                Color::Unvisited => {
                    colors[required] = Color::Visiting;
                    stack.push((required, 0));
                }
            }
        }
    }

    None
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

fn validate_enabled_requirements(
    statuses: &Statuses,
    modules: &[ModuleMetadata],
    requires: &[Vec<usize>],
) -> Result<()> {
    for (position, module) in modules.iter().enumerate() {
        if !status_for(statuses, module.name()) {
            continue;
        }

        for required in &requires[position] {
            let required_name = modules[*required].name();

            if !status_for(statuses, required_name) {
                return Err(Error::UnmetRequirement {
                    module: module.name(),
                    required: required_name,
                });
            }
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
