use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::rule_examples;

pub struct GpuiPreviewRouting;

impl GpuiPreviewRouting {
    pub const NAME: &'static str = "gpui_preview_routing";
    pub const CODE: &'static str = "LELEGPUI004";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Tests,
        summary: "Every `*_ui_png_preview` and `*_ui_mp4_preview` fn must be a plain, zero-argument `#[test]`.",
        why: "A preview declared with the wrong test attribute or a non-test signature is skipped by the normal test pass, so its rendered output is never checked.",
        fix: "Declare the preview as `#[test] fn <view>_ui_png_preview()` (or `*_ui_mp4_preview()`) with no arguments and no `async`.",
        bad: rule_examples!("gpui_preview_routing/bad"),
        good: rule_examples!("gpui_preview_routing/good"),
    };
}

#[rustfmt::skip]
impl Rule for GpuiPreviewRouting {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    fn namespace(&self) -> &'static str { "gpui" }
    #[atomic_delegate(GpuiPreviewRouting, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl GpuiPreviewRouting {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(Self));
    }
}

// no test_usage necessary
