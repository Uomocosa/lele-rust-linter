use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;
use serde::Deserialize;

use derive_more::Deref;

use crate::CrateLintConfig;
use crate::CrateToml;
use crate::DunderPath;
use crate::Error;
use crate::Linter;
use crate::Project;
use crate::RuleAlias;
use crate::RuleTable;
use crate::WorkspaceConfig;
use crate::WorkspaceSection;
use crate::WorkspaceToml;
use crate::RULE_ALIASES;

pub const CONFIG_FILENAME: &str = "lele.toml";

#[derive(Deserialize, Debug, Default, Deref)]
pub struct Config(pub Option<CrateLintConfig>);

#[atomic_delegates]
impl TryFrom<&Path> for Config {
    type Error = Error;
    fn try_from(path: &Path) -> Result<Self, Self::Error> {}
}

#[atomic_delegates]
impl Config {
    pub fn dunder_paths(&self) -> Vec<DunderPath> {}
    pub fn resolve(
        linter: &Linter,
        explicit: Option<&Path>,
        project: &Project,
    ) -> Result<(Config, PathBuf), Error> {
    }
    pub fn load_at(path: &Path, fallback: &Path) -> Result<(Config, PathBuf), Error> {}
    pub fn layout_roots(&self) -> Vec<PathBuf> {}
    pub fn layout_methods_root(&self) -> PathBuf {}
    pub fn try_from_workspace_path(path: &Path) -> Result<WorkspaceToml, Error> {}
    pub fn try_from_crate_path(path: &Path) -> Result<CrateToml, Error> {}
    pub fn resolve_for_crate(
        linter: &Linter,
        workspace: &WorkspaceConfig,
        crate_dir: &Path,
    ) -> Result<(Config, PathBuf), Error> {
    }
    pub fn resolve_standalone(
        linter: &Linter,
        path: &Path,
        fallback: &Path,
    ) -> Result<(Config, PathBuf), Error> {
    }
}

#[rustfmt::skip]
impl Config {
    pub(crate) fn is_synthesized_off(table: &RuleTable) -> bool { table.synthesized_off }
    pub(crate) fn merge_rules(workspace: &WorkspaceSection, crate_file: &CrateToml, names: &BTreeSet<String>) -> Result<CrateLintConfig, Error> { Self::merge_rules_with_aliases(workspace, crate_file, names, RULE_ALIASES) }
}

#[atomic_delegates]
impl Config {
    pub(crate) fn merge_rules_with_aliases(
        workspace: &WorkspaceSection,
        crate_file: &CrateToml,
        names: &BTreeSet<String>,
        aliases: &[RuleAlias],
    ) -> Result<CrateLintConfig, Error> {
    }
    pub(crate) fn combine_aliased_rule_tables(tables: &[RuleTable]) -> RuleTable {}
    pub(crate) fn validate_rule_knobs(config: &CrateLintConfig) -> Result<(), Error> {}
}

// no test_usage necessary
