use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use rule_examples_macro::lele_rule;

pub struct NoInnerFns;

#[lele_rule(
    code = "LELE021",
    name = "no_inner_fns",
    category = Delegates,
    summary = "No `fn` inside a function body, except a tree walk's inner `fn recursion`.",
    why = "A nested helper hides from the type that owns it; only the recursion's own walk belongs inside its public function (RATIONALE §11).",
    fix = "Lift the inner `fn` out of the body into a `pub(crate)` method or associated fn of the type that owns the outer function; only a tree walk's `fn recursion` may stay inside.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoInnerFns {
    #[atomic_delegate(NoInnerFns, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
