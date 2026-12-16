use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct PreviewCentered;

#[lele_rule(
    code = "LELEBEVY008",
    name = "preview_centered",
    category = Tests,
    summary = "A preview whose scene is `Kind::System` or `Kind::Component` must centre its UI: its `build` (or a sibling fn it reaches) must call `lele_bevy_preview::scene::centered_root()` or add `lele_bevy_preview::scene::bevy_systems::center_roots`.",
    why = "Parentless UI nodes lay out at the window's (0,0), so isolated system/component previews pile into the top-left corner, overlap each other and hide state changes; `Plugin`/`App` previews keep their real layout and are exempt.",
    fix = "Call `lele_bevy_preview::scene::centered_root()` in the scene's `build`, or add the `lele_bevy_preview::scene::bevy_systems::center_roots` system.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for PreviewCentered {
    #[atomic_delegate(PreviewCentered, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
