use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct GpuiStatePreview;

#[lele_rule(
    code = "LELEGPUI003",
    name = "gpui_state_preview",
    category = Tests,
    summary = "A render type whose style depends on state must have a `*_ui_png_preview` that builds at least two distinct states.",
    why = "One state cannot show a style branch; a preview that renders only one state makes the conditional styling invisible to review.",
    fix = "Make the `*_ui_png_preview` build at least two distinct values of the render type, one per styled state.",
    namespace = "gpui",
)]
#[rustfmt::skip]
impl Rule for GpuiStatePreview {
    #[atomic_delegate(GpuiStatePreview, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
