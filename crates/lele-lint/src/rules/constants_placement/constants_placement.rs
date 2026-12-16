use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleRelation;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;
use std::path::PathBuf;

pub struct ConstantsPlacement;

#[lele_rule(
    code = "LELE019",
    name = "constants_placement",
    category = Layout,
    summary = "A constant lives in the nearest `constants.rs` (or `__basic__/constants.rs`) shared by all its users.",
    why = "Constants placed too high leak across domains; placed too low they get duplicated. Every expression or type path whose last segment is the const counts, bare or qualified; `use` items never count, the defining file is never a user, files under `src/testing/` are never checked, and usages inside `#[cfg(test)]` modules never count.",
    fix = "Move the constant into `constants.rs` (or `__basic__/constants.rs`) of the nearest folder that contains every file using it, creating the file if needed, and import it from there.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for ConstantsPlacement {
    #[atomic_delegate(ConstantsPlacement, Rule)]
    fn relations(&self) -> &'static [RuleRelation] {}
    #[atomic_delegate(ConstantsPlacement, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl ConstantsPlacement {
    pub(crate) fn sibling_constants(rel_path: &Path, project: &Project) -> PathBuf {
        Self::constants_target(project, &Self::parent_dir(rel_path))
    }
    pub(crate) fn parent_dir(rel_path: &Path) -> PathBuf {
        rel_path.parent().map(Path::to_path_buf).unwrap_or_default()
    }
}

#[atomic_delegates]
impl ConstantsPlacement {
    pub(crate) fn clamp_flat_dir(ancestor: &Path, project: &Project) -> PathBuf {}
    pub(crate) fn collect_defined_consts(
        parsed_files: &HashMap<PathBuf, syn::File>,
    ) -> HashMap<String, Vec<PathBuf>> {
    }
    pub(crate) fn collect_const_usages(
        parsed_files: &HashMap<PathBuf, syn::File>,
        defined: &HashMap<String, Vec<PathBuf>>,
    ) -> HashMap<(String, PathBuf), HashSet<PathBuf>> {
    }
    pub(crate) fn check_fn_file_const(
        name: &str,
        rel_path: &Path,
        project: &Project,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_lift_to_ancestor(
        name: &str,
        rel_path: &Path,
        users: &HashSet<PathBuf>,
        project: &Project,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_lower_to_subdir(
        name: &str,
        rel_path: &Path,
        users: &HashSet<PathBuf>,
        project: &Project,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn constants_target(project: &Project, dir: &Path) -> PathBuf {}
    pub(crate) fn common_ancestor_dir(users: &HashSet<PathBuf>, project: &Project) -> PathBuf {}
    pub(crate) fn common_prefix(a: &Path, b: &Path) -> PathBuf {}
    pub(crate) fn strip_trailing_code_dunders(dir: &Path, project: &Project) -> PathBuf {}
}

// no test_usage necessary
