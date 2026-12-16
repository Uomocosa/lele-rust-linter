use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct BevyUiMp4;

#[lele_rule(
    code = "LELEBEVY004",
    name = "bevy_ui_mp4",
    category = Tests,
    summary = "A file that spawns UI reachable from production and drives it over time (`Time`, `Timer`, animation) must ship a `*_ui_mp4_preview` test whose `Scene` has a `Timeline`.",
    why = "Static frames cannot show motion; a time-driven UI needs a recorded clip to be reviewable. One-tick input changes are covered by `bevy_ui_restyle`'s before/after states instead.",
    fix = "Add a `*_ui_mp4_preview` `#[test]` whose `Scene` has a `Timeline` that drives the time-based UI; see the bevy-ui-preview skill.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for BevyUiMp4 {
    #[atomic_delegate(BevyUiMp4, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
