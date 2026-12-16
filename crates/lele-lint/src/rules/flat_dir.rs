use crate::rules;
use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::FlatDirEntry;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::path::Path;
use std::path::PathBuf;

pub struct FlatDir;

#[lele_rule(
    code = "LELE044",
    name = "flat_dir",
    category = Layout,
    summary = "A `[[flat_dir]]` dir holds only files, no subdirectories.",
    why = "A flat dir holds one file per item with shared items at the crate root; a subdirectory hides files from that layout and invites the nesting the flat layout forbids.",
    fix = "Move the nested files up into the flat dir itself, or delete the `[[flat_dir]]` entry if the dir is meant to nest.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for FlatDir {
    #[atomic_delegate(FlatDir, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl FlatDir {
    pub(crate) fn crate_relative_path(project: &Project, rel_path: &Path) -> PathBuf {
        if project.src_index_for_rel(rel_path) == 0 {
            Path::new("src").join(rel_path)
        } else {
            rel_path.to_path_buf()
        }
    }
    pub(crate) fn crate_relative_flat_dir(project: &Project, flat: &FlatDirEntry) -> PathBuf {
        let base = project.config_base();
        let prefix = rules::boundary_imports::BoundaryImports::base_prefix(project, &base);
        flat.path
            .strip_prefix(&prefix)
            .map(Path::to_path_buf)
            .unwrap_or_else(|_| flat.path.clone())
    }
}

#[atomic_delegates]
impl FlatDir {
    pub(crate) fn validate_flat_dir(flat: &FlatDirEntry, base: &Path) -> Vec<RuleViolation> {}
}

// no test_usage necessary
