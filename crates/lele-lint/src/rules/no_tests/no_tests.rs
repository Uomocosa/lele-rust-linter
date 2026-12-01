use crate::rules;
use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use rule_examples_macro::rule_examples;
use syn::visit::Visit;

pub struct NoTests;

impl NoTests {
    pub const NAME: &'static str = "no_tests";
    pub const CODE: &'static str = "LELE045";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Tests,
        summary: "Files under a `no_tests` folder hold no `#[cfg(test)]` or `#[test]`.",
        why: "Data and generated-mirror folders are covered where their types are used; tests there duplicate that coverage and rot with the mirror.",
        fix: "Delete the `#[cfg(test)]` block or `#[test]` from the file under the listed folder and cover the behaviour in the test of the method or function that uses the type. A `[rules.lint.no_tests]` entry (`folders`, `level`, no `mode`) lists the folders.",
        bad: rule_examples!("no_tests/bad"),
        good: rule_examples!("no_tests/good"),
    };
}

#[rustfmt::skip]
impl Rule for NoTests {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    #[atomic_delegate(NoTests, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl NoTests {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(NoTests));
    }
}

impl NoTests {
    pub(crate) fn test_attr_line(file: &syn::File) -> Option<usize> {
        let mut visitor = rules::no_tests::test_attr_visitor::TestAttrVisitor::default();
        visitor.visit_file(file);
        *visitor
    }
}

// no test_usage necessary
