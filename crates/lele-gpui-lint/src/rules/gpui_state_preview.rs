use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::rule_examples;

pub struct GpuiStatePreview;

impl GpuiStatePreview {
    pub const NAME: &'static str = "gpui_state_preview";
    pub const CODE: &'static str = "LELEGPUI003";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Tests,
        summary: "A render type whose style depends on state must have a `*_ui_png_preview` that builds at least two distinct states.",
        why: "One state cannot show a style branch; a preview that renders only one state makes the conditional styling invisible to review.",
        fix: "Make the `*_ui_png_preview` build at least two distinct values of the render type, one per styled state.",
        bad: rule_examples!("gpui_state_preview/bad"),
        good: rule_examples!("gpui_state_preview/good"),
    };
}

#[rustfmt::skip]
impl Rule for GpuiStatePreview {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    fn namespace(&self) -> &'static str { "gpui" }
    #[atomic_delegate(GpuiStatePreview, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl GpuiStatePreview {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(Self));
    }
}

// no test_usage necessary
