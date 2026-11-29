use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::rule_examples;

pub struct GpuiRenderPng;

impl GpuiRenderPng {
    pub const NAME: &'static str = "gpui_render_png";
    pub const CODE: &'static str = "LELEGPUI001";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Tests,
        summary: "A render type constructed in production must have a `*_ui_png_preview` test.",
        why: "A view that is never rendered cannot be reviewed; the named preview test is the contract that forces an artifact for every production render type.",
        fix: "Add a `#[test] fn <type_snake>_ui_png_preview()` to the file that defines the render type.",
        bad: rule_examples!("gpui_render_png/bad"),
        good: rule_examples!("gpui_render_png/good"),
    };
}

#[rustfmt::skip]
impl Rule for GpuiRenderPng {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    fn namespace(&self) -> &'static str { "gpui" }
    #[atomic_delegate(GpuiRenderPng, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl GpuiRenderPng {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(Self));
    }
}

// no test_usage necessary
