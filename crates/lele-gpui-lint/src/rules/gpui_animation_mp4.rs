use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::rule_examples;

pub struct GpuiAnimationMp4;

impl GpuiAnimationMp4 {
    pub const NAME: &'static str = "gpui_animation_mp4";
    pub const CODE: &'static str = "LELEGPUI002";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Tests,
        summary: "A render type constructed in production that animates must have a `*_ui_mp4_preview` test.",
        why: "Static frames cannot show motion; an animated render type needs a recorded clip to be reviewable.",
        fix: "Add a `#[test] fn <type_snake>_ui_mp4_preview()` to the file that defines the render type.",
        bad: rule_examples!("gpui_animation_mp4/bad"),
        good: rule_examples!("gpui_animation_mp4/good"),
    };
}

#[rustfmt::skip]
impl Rule for GpuiAnimationMp4 {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    fn namespace(&self) -> &'static str { "gpui" }
    #[atomic_delegate(GpuiAnimationMp4, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl GpuiAnimationMp4 {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(Self));
    }
}

// no test_usage necessary
