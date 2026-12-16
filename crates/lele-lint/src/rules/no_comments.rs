use rule_examples_macro::lele_rule;

use crate::traits::Rule;
use crate::Category;
use crate::Entry;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;

pub struct NoComments;

#[lele_rule(
    code = "LELECORE015",
    name = "no_comments",
    category = Style,
    summary = "No comments in `src/` or `mtds/`, except `///` doc comments in `constants.rs` and under a `docs` folder, and a final `// no test_usage necessary`.",
    why = "Names, signatures and the usage test carry the meaning; comments drift from the code they describe. A constant's name cannot say why its value holds, so `constants.rs` may keep `///` history notes recording where a value came from and what was measured.",
    fix = "Delete the comment and move its meaning into names, types or the `test_usage` test; in a file named exactly `constants.rs` keep `///` history notes, under a `[rules.lint.docs]` folder keep `///` item docs, and delete `//` and `/* */`.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoComments {
    #[atomic_delegate(NoComments, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl NoComments {
    pub(crate) fn is_allowlisted(text: &str) -> bool { text.trim() == "// no test_usage necessary" }
}

#[atomic_delegates]
impl NoComments {
    pub(crate) fn scan_entries(entries: &[Entry], project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
