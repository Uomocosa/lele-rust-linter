use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct GpuiAnimationMp4;

#[lele_rule(
    code = "LELEGPUI002",
    name = "gpui_animation_mp4",
    category = Tests,
    summary = "A render type constructed in production that animates must have a `*_ui_mp4_preview` test.",
    why = "Static frames cannot show motion; an animated render type needs a recorded clip to be reviewable.",
    fix = "Add a `#[test] fn <type_snake>_ui_mp4_preview()` to the file that defines the render type.",
    namespace = "gpui",
)]
#[rustfmt::skip]
impl Rule for GpuiAnimationMp4 {
    #[atomic_delegate(GpuiAnimationMp4, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
