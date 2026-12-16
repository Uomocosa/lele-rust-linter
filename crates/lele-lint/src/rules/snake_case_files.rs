use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;

pub struct SnakeCaseFiles;

#[lele_rule(
    code = "LELECORE002",
    name = "snake_case_files",
    category = Layout,
    summary = "File and folder names are snake_case.",
    why = "Module names are derived from file names; one casing keeps paths predictable.",
    fix = "Rename the file or folder to snake_case and update the `mod` line that declares it.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for SnakeCaseFiles {
    #[atomic_delegate(SnakeCaseFiles, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl SnakeCaseFiles {
    pub(crate) fn extract_name(path: &std::path::Path, is_dir: bool) -> Option<&str> {
        if is_dir {
            path.file_name().and_then(|n| n.to_str())
        } else {
            path.file_stem().and_then(|n| n.to_str())
        }
    }
}

#[atomic_delegates]
impl SnakeCaseFiles {
    pub(crate) fn is_allowed_dunder(project: &Project, name: &str) -> bool {}
    pub(crate) fn is_snake_case(name: &str) -> bool {}
}

// no test_usage necessary
