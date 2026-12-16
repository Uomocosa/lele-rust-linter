use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

use crate::scan;

pub struct PreviewRouting;

#[lele_rule(
    code = "LELEBEVY007",
    name = "preview_routing",
    category = Tests,
    summary = "Every `*_ui_png_preview`, `*_ui_mp4_preview` and `*_ui_scene_preview` fn must be a `#[test]` that calls `lele_bevy_preview::run(...)` and checks its result with `.expect(..)`, `.unwrap()` or `?`.",
    why = "A preview test that renders and asserts nothing can pass while producing a blank frame; routing through the harness and checking its `Result` makes `NoVisual`/`StaticClip` fail the test.",
    fix = "Make the preview fn a `#[test]` that calls `lele_bevy_preview::run(...)` and checks the result with `?`, `.unwrap()` or `.expect(..)`.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for PreviewRouting {
    #[atomic_delegate(PreviewRouting, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl PreviewRouting {
    pub(crate) fn problems(preview: &scan::Preview) -> Vec<String> {}
}

// no test_usage necessary
