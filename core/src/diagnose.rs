//! Offline diagnosis of a module inventory against a status file.
//!
//! [`diagnose`] never fails. Every problem becomes a [`Finding`], so a broken
//! status file, an unknown enabled module, a requirement that is disabled, or a
//! requirement cycle can be reported instead of aborting a load.

use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

use crate::metadata::{ModuleMetadata, is_valid_name};
use crate::registry::find_cycle;

/// How serious a finding is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The application cannot start, or a module cannot work as configured.
    Error,
    /// The configuration is suspicious but the application starts.
    Warning,
}

impl Level {
    /// The level as it appears in reports, `error` or `warning`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warning => "warning",
        }
    }
}

/// One problem found while comparing an inventory with a status file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    level: Level,
    code: &'static str,
    message: String,
}

impl Finding {
    /// How serious the finding is.
    #[must_use]
    pub const fn level(&self) -> Level {
        self.level
    }

    /// A stable identifier for the kind of problem, safe to match in scripts.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// The problem in one sentence.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

/// Every problem found in one status file, in the order they were checked.
#[derive(Debug, Clone)]
pub struct Diagnosis {
    path: PathBuf,
    findings: Vec<Finding>,
}

impl Diagnosis {
    /// The status file that was checked.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The findings, in check order.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// Whether the configuration has no error-level findings.
    #[must_use]
    pub fn is_ok(&self) -> bool {
        self.errors() == 0
    }

    /// How many findings are errors.
    #[must_use]
    pub fn errors(&self) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.level == Level::Error)
            .count()
    }

    /// How many findings are warnings.
    #[must_use]
    pub fn warnings(&self) -> usize {
        self.findings
            .iter()
            .filter(|finding| finding.level == Level::Warning)
            .count()
    }
}

/// Compare a status file with a compiled inventory without aborting on problems.
///
/// This is the check to run before a deploy, against a file produced somewhere
/// else, or from a test, because it does not need a started application.
#[must_use]
pub fn diagnose(
    path: impl AsRef<Path>,
    modules: impl IntoIterator<Item = ModuleMetadata>,
) -> Diagnosis {
    let path = path.as_ref().to_owned();
    let modules: Vec<_> = modules.into_iter().collect();
    let mut report = Report::default();

    let statuses = read_statuses(&path, &mut report);
    let index = check_inventory(&modules, &mut report);

    if let Some(cycle) = find_cycle(&cycle_edges(&modules, &index), &modules) {
        report.error(
            "requirement-cycle",
            format!("module requirements form a cycle: {cycle}"),
        );
    }

    check_statuses(&statuses, &modules, &index, &mut report);

    Diagnosis {
        path,
        findings: report.findings,
    }
}

#[derive(Default)]
struct Report {
    findings: Vec<Finding>,
}

impl Report {
    fn error(&mut self, code: &'static str, message: String) {
        self.findings.push(Finding {
            level: Level::Error,
            code,
            message,
        });
    }

    fn warning(&mut self, code: &'static str, message: String) {
        self.findings.push(Finding {
            level: Level::Warning,
            code,
            message,
        });
    }
}

fn read_statuses(path: &Path, report: &mut Report) -> BTreeMap<String, bool> {
    let contents = match fs::read_to_string(path) {
        Ok(contents) => contents,
        Err(source) if source.kind() == std::io::ErrorKind::NotFound => {
            report.warning(
                "status-file-missing",
                format!(
                    "`{}` does not exist, so every module is disabled",
                    path.display()
                ),
            );

            return BTreeMap::new();
        }
        Err(source) => {
            report.error(
                "status-file-unreadable",
                format!("cannot read `{}`: {source}", path.display()),
            );

            return BTreeMap::new();
        }
    };

    match serde_json::from_str(&contents) {
        Ok(statuses) => statuses,
        Err(source) => {
            report.error(
                "status-file-invalid",
                format!(
                    "`{}` is not a JSON object of module names to booleans: {source}",
                    path.display()
                ),
            );

            BTreeMap::new()
        }
    }
}

/// Reports invalid and duplicate names, and returns the lookup for the rest.
fn check_inventory(modules: &[ModuleMetadata], report: &mut Report) -> HashMap<String, usize> {
    let mut index = HashMap::with_capacity(modules.len());

    for (position, module) in modules.iter().enumerate() {
        if !is_valid_name(module.name()) {
            report.error(
                "invalid-module-name",
                format!("`{}` is not a valid module name", module.name()),
            );

            continue;
        }

        let normalized = module.name().to_ascii_lowercase();

        if index.contains_key(&normalized) {
            report.error(
                "duplicate-module-name",
                format!("more than one module is named `{}`", module.name()),
            );

            continue;
        }

        index.insert(normalized, position);
    }

    for module in modules {
        for required in module.requires() {
            if !index.contains_key(&required.to_ascii_lowercase()) {
                report.error(
                    "unknown-requirement",
                    format!(
                        "`{}` requires `{required}`, which is not compiled into this application",
                        module.name()
                    ),
                );
            }
        }
    }

    index
}

/// Requirement edges, skipping requirements that are already reported as unknown.
fn cycle_edges(modules: &[ModuleMetadata], index: &HashMap<String, usize>) -> Vec<Vec<usize>> {
    modules
        .iter()
        .map(|module| {
            module
                .requires()
                .iter()
                .filter_map(|required| index.get(&required.to_ascii_lowercase()).copied())
                .collect()
        })
        .collect()
}

fn check_statuses(
    statuses: &BTreeMap<String, bool>,
    modules: &[ModuleMetadata],
    index: &HashMap<String, usize>,
    report: &mut Report,
) {
    for (name, enabled) in statuses {
        if index.contains_key(&name.to_ascii_lowercase()) {
            continue;
        }

        if *enabled {
            report.error(
                "unknown-enabled-module",
                format!("`{name}` is enabled but not compiled into this application"),
            );
        } else {
            report.warning(
                "stale-status-entry",
                format!("`{name}` is listed as disabled but no such module is compiled; the entry can be removed"),
            );
        }
    }

    for module in modules {
        if !is_enabled(statuses, module.name()) {
            continue;
        }

        for required in module.requires() {
            if index.contains_key(&required.to_ascii_lowercase()) && !is_enabled(statuses, required)
            {
                report.error(
                    "requirement-disabled",
                    format!(
                        "`{}` is enabled but its requirement `{required}` is disabled",
                        module.name()
                    ),
                );
            }
        }
    }
}

fn is_enabled(statuses: &BTreeMap<String, bool>, name: &str) -> bool {
    statuses
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .is_some_and(|(_, enabled)| *enabled)
}
