use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct GpuiPreviewRouting;

#[lele_rule(
    code = "LELEGPUI004",
    name = "gpui_preview_routing",
    category = Tests,
    summary = "Every `*_ui_png_preview` and `*_ui_mp4_preview` fn must be a plain, zero-argument `#[test]`.",
    why = "A preview declared with the wrong test attribute or a non-test signature is skipped by the normal test pass, so its rendered output is never checked.",
    fix = "Declare the preview as `#[test] fn <view>_ui_png_preview()` (or `*_ui_mp4_preview()`) with no arguments and no `async`.",
    namespace = "gpui",
)]
#[rustfmt::skip]
impl Rule for GpuiPreviewRouting {
    #[atomic_delegate(GpuiPreviewRouting, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
