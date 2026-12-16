use crate::rules;
use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use rule_examples_macro::lele_rule;
use syn::visit::Visit;

pub struct NoTests;

#[lele_rule(
    code = "LELE045",
    name = "no_tests",
    category = Tests,
    summary = "Files under a `no_tests` folder hold no `#[cfg(test)]` or `#[test]`.",
    why = "Data and generated-mirror folders are covered where their types are used; tests there duplicate that coverage and rot with the mirror.",
    fix = "Delete the `#[cfg(test)]` block or `#[test]` from the file under the listed folder and cover the behaviour in the test of the method or function that uses the type. A `[rules.lint.no_tests]` entry (`folders`, `level`, no `mode`) lists the folders.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoTests {
    #[atomic_delegate(NoTests, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl NoTests {
    pub(crate) fn test_attr_line(file: &syn::File) -> Option<usize> {
        let mut visitor = rules::no_tests::test_attr_visitor::TestAttrVisitor::default();
        visitor.visit_file(file);
        *visitor
    }
}

// no test_usage necessary
