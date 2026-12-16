use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use rule_examples_macro::lele_rule;

pub struct HelpersAreMethods;

#[lele_rule(
    code = "LELECORE005",
    name = "helpers_are_methods",
    category = Delegates,
    summary = "No private `fn` in `src/`: a helper is a `pub(crate)` method or associated fn of the type it serves, never a private free fn or a private method. `fn main` in `main.rs` or a `src/bin/*.rs` binary and test code are exempt.",
    why = "`src/` lists types and what each can do; `pub` vs `pub(crate)` on the type's own methods tells API from internal machinery, so no helper hides outside the type.",
    fix = "Turn the private `fn` into a `pub(crate)` method or associated fn of the type it serves: an inline one-liner, or — where the body goes is decided by the `mtds` rule when it is enabled — an `#[atomic_delegates]` shell with its body in `mtds/<type>/<fn>.rs`.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for HelpersAreMethods {
    #[atomic_delegate(HelpersAreMethods, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
