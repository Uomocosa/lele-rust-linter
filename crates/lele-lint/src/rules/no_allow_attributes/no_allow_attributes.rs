use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;

pub struct NoAllowAttributes;

#[lele_rule(
    code = "LELECORE011",
    name = "no_allow_attributes",
    category = Style,
    summary = "No `#[allow(...)]`/`#[expect(...)]` unless whitelisted in `lele.toml` with the exact lint, file and a reason (the file is relative to that lele.toml).",
    why = "Every silenced lint is a decision the user made on purpose, recorded with its reason.",
    fix = "Remove the `#[allow]`/`#[expect]` and fix the code the lint points at; a whitelist entry in `lele.toml` is the user's decision, never yours.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoAllowAttributes {
    #[atomic_delegate(NoAllowAttributes, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl NoAllowAttributes {
    pub(crate) fn lint_paths(attr: &syn::Attribute) -> Vec<String> {}
}

// no test_usage necessary
