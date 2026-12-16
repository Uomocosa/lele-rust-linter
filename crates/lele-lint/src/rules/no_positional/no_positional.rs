use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use rule_examples_macro::lele_rule;

pub struct NoPositional;

#[lele_rule(
    code = "LELECORE008",
    name = "no_positional",
    category = Types,
    summary = "No positional field access (`.0`, `.1`).",
    why = "A single-field newtype derefs to its value and multi-field types have names, so a number never stands for a meaning.",
    fix = "Replace `.0` with deref (`*value`) on single-field newtypes; give tuple structs with two or more fields named fields; destructure a plain tuple instead (`let (a, b) = pair;`).",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoPositional {
    #[atomic_delegate(NoPositional, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
