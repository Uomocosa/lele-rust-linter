use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct GpuiRenderPng;

#[lele_rule(
    code = "LELEGPUI001",
    name = "gpui_render_png",
    category = Tests,
    summary = "A render type constructed in production must have a `*_ui_png_preview` test.",
    why = "A view that is never rendered cannot be reviewed; the named preview test is the contract that forces an artifact for every production render type.",
    fix = "Add a `#[test] fn <type_snake>_ui_png_preview()` to the file that defines the render type.",
    namespace = "gpui",
)]
#[rustfmt::skip]
impl Rule for GpuiRenderPng {
    #[atomic_delegate(GpuiRenderPng, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
