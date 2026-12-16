use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct BevyUi;

#[lele_rule(
    code = "LELEBEVY003",
    name = "bevy_ui",
    category = Tests,
    summary = "A file whose visual spawn is reachable from production must ship a `*_ui_png_preview` test whose `Scene::build` renders that spawn (or the file's `Plugin`) through `lele_bevy_preview::run(...)`.",
    why = "UI that is never rendered cannot be reviewed; the named preview test is the contract that forces an artifact for every production visual, and naming the real spawner keeps it from rendering a copy.",
    fix = "Add a `*_ui_png_preview` `#[test]` to the file whose `Scene::build` spawns that UI (or adds its `Plugin`) and runs it through `lele_bevy_preview::run(...)`; see the bevy-ui-preview skill.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for BevyUi {
    #[atomic_delegate(BevyUi, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
