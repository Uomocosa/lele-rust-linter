use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::path::PathBuf;

pub struct ClippyConfig;

#[lele_rule(
    code = "LELECORE012",
    name = "clippy_config",
    category = Config,
    summary = "`Cargo.toml` has `[lints.clippy]` with `pedantic`/`nursery` denied at priority -1 and the 13 required deny lints (or inherits them from the workspace). `clippy.toml` sets `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests` and `allow-indexing-slicing-in-tests` to `true`.",
    why = "Every crate gets the same strict baseline, so no crate silently allows unwraps, panics or lossy casts. Tests may unwrap and index freely; production code may not. The nearest `clippy.toml` (or `.clippy.toml`) in the crate directory or any parent directory is used, walking up to the filesystem root.",
    fix = "Add the `[lints.clippy]` block shown by `lele-lint --explain LELECORE012` to `Cargo.toml`, or `[lints] workspace = true` in a workspace that defines it. Add `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests` and `allow-indexing-slicing-in-tests` set to `true` in the nearest `clippy.toml` (or `.clippy.toml`) in the crate directory or any parent directory.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for ClippyConfig {
    #[atomic_delegate(ClippyConfig, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl ClippyConfig {
    pub(crate) fn inherits_workspace_lints(value: &toml::Value) -> bool {}
    pub(crate) fn is_deny_with_priority(value: &toml::Value, require_priority: bool) -> bool {}
    pub(crate) fn resolve_clippy_table(
        value: &toml::Value,
        project: &Project,
        cargo_path: &PathBuf,
    ) -> Option<toml::value::Table> {
    }
    pub(crate) fn find_workspace_root(project: &Project) -> Option<PathBuf> {}
    pub(crate) fn clippy_config_clippy_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
