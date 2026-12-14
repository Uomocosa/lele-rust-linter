use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Origin;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::rule_examples;
use std::path::Path;

pub struct TestUsage;

impl TestUsage {
    pub const NAME: &'static str = "test_usage";
    pub const CODE: &'static str = "LELECORE006";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Tests,
        summary: "Every non-trivial file has a `#[cfg(test)] mod tests` with a `test_usage` test, or ends with `// no test_usage necessary`. Plain-data files (including alias-only files) and `__bevy_systems__/` system files need neither a test nor the opt-out.",
        why: "The usage test is the function's documentation: it shows how to call it and proves it works.",
        fix: "Add `#[cfg(test)] mod tests { #[test] fn test_usage() { .. } }` that calls the file's item and asserts its result; only a file with nothing to test ends with `// no test_usage necessary`. Plain-data files and `__bevy_systems__/` system files need no test and no opt-out — delete a stray opt-out there. A `[rules.lint.test_usage]` entry with `mode = \"branching-only\"` and `folders` requires a test in those folders only when the file's primary type has a branching (`if`/`match`/`?`/loop) body. Files under an active `[rules.lint.no_tests]` folder need no test and no opt-out.",
        bad: rule_examples!("test_usage/bad"),
        good: rule_examples!("test_usage/good"),
    };
}

#[rustfmt::skip]
impl Rule for TestUsage {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    #[atomic_delegate(TestUsage, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl TestUsage {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(TestUsage));
    }
}

#[atomic_delegates]
impl TestUsage {
    pub(crate) fn opt_out_at_end(content: &str) -> bool {}
    pub(crate) fn reads_opt_out(path: &Path) -> bool {}
    pub(crate) fn is_exempt(
        origin: Origin,
        rel_path: &Path,
        file: &syn::File,
        project: &Project,
    ) -> bool {
    }
    pub(crate) fn is_pure_module_tree(file: &syn::File) -> bool {}
    pub(crate) fn is_plain_data(file: &syn::File) -> bool {}
    pub(crate) fn is_alias_only(file: &syn::File) -> bool {}
    pub(crate) fn is_forbidden_file(rel_path: &Path, file: &syn::File) -> bool {}
    pub(crate) fn needs_no_test_usage(
        origin: Origin,
        rel_path: &Path,
        file: &syn::File,
        project: &Project,
    ) -> bool {
    }
    pub(crate) fn is_type_only(file: &syn::File) -> bool {}
    pub(crate) fn is_default_only_impl(impl_block: &syn::ItemImpl) -> bool {}
    pub(crate) fn is_atomic_delegate_only(file: &syn::File) -> bool {}
    pub(crate) fn is_likely_delegate_impl(impl_block: &syn::ItemImpl) -> bool {}
    pub(crate) fn in_test_usage_folders(project: &Project, rel_path: &Path) -> bool {}
    pub(crate) fn block_has_branching(block: &syn::Block) -> bool {}
    pub(crate) fn file_has_branching(
        rel_path: &Path,
        file: &syn::File,
        project: &Project,
        origin: Origin,
    ) -> bool {
    }
}

// no test_usage necessary
