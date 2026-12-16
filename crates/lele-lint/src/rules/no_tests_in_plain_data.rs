use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::ItemMarker;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use syn::spanned::Spanned;

pub struct NoTestsInPlainData;

#[lele_rule(
    code = "LELETEST004",
    name = "no_tests_in_plain_data",
    category = Tests,
    summary = "No `#[cfg(test)]` in plain-data files (plain structs/enums, pure `mod.rs`/`lib.rs`, `constants.rs`). No `#[cfg(test)]` inside `__basic__/` containers.",
    why = "Plain data has no behaviour of its own; it is tested through the code that uses it. Tuning values live in constants.rs and are not asserted (D8). Containers hold declarations only; test the function or method that uses the types instead.",
    fix = "Delete the `#[cfg(test)]` block from the plain-data file or the `__basic__/` file and test the method or function that uses the type instead.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoTestsInPlainData {
    #[atomic_delegate(NoTestsInPlainData, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl NoTestsInPlainData {
    pub(crate) fn cfg_test_line(item: &syn::Item) -> Option<usize> {
        match item {
            syn::Item::Mod(module)
                if module
                    .attrs
                    .iter()
                    .any(|attr| ItemMarker(attr).is_cfg_test()) =>
            {
                Some(module.span().start().line)
            }
            syn::Item::Fn(function)
                if function
                    .attrs
                    .iter()
                    .any(|attr| ItemMarker(attr).is_cfg_test()) =>
            {
                Some(function.span().start().line)
            }
            _ => None,
        }
    }
}

#[atomic_delegates]
impl NoTestsInPlainData {
    pub(crate) fn no_dunder_tests_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
