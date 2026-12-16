use crate::rules;
use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::collections::HashSet;
use std::path::Path;

#[path = "no_stutter/__basic__/mod.rs"]
mod basic;
pub(crate) mod stutter_visitor;
pub(crate) use basic::structs::StutterHit;
pub(crate) use stutter_visitor::StutterVisitor;

pub struct NoStutter;

#[lele_rule(
    code = "LELE012",
    name = "no_stutter",
    category = Types,
    summary = "A type does not repeat its folder's name (`freenet::Client`, not `freenet::FreenetClient`). No `meters::Meters` paths for crate-root modules: import the type once and write `Meters`.",
    why = "Code always says `freenet::Client` through the domain prefix, so the prefix in the type name is said twice. The module and type say the same word twice; the type name alone is already unambiguous.",
    fix = "Drop the folder name from the type name (`freenet::FreenetClient` → `freenet::Client`) and update every use. Import the type once (`use crate::Meters;`) and write `Meters` instead of `meters::Meters`.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoStutter {
    #[atomic_delegate(NoStutter, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl NoStutter {
    pub(crate) fn root_module_stems(project: &Project) -> HashSet<String> {
        let mut stems = HashSet::new();
        for rel in project.parsed_files.keys() {
            let count = rel.components().count();
            let is_extra_top = count == 2 && project.src_index_for_rel(rel) != 0;
            if count == 1 || is_extra_top {
                if let Some(stem) = Self::stem_name(rel) {
                    stems.insert(stem);
                }
            }
        }
        stems
    }
}

#[atomic_delegates]
impl NoStutter {
    pub(crate) fn parent_dir_name(rel_path: &Path) -> Option<String> {}
    pub(crate) fn primary_exposed_type(file: &syn::File, stem: &str) -> Option<String> {}
    pub(crate) fn strip_dir_prefix(snake: &str, dir: &str) -> Option<String> {}
    pub(crate) fn stem_name(rel_path: &Path) -> Option<String> {}
    pub(crate) fn collect_stutter(
        path: &syn::Path,
        root_stems: &HashSet<String>,
        hits: &mut Vec<rules::no_stutter::StutterHit>,
    ) {
    }
    pub(crate) fn no_stuttered_path_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
