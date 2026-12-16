use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct BevyPluginScene;

#[lele_rule(
    code = "LELEBEVY006",
    name = "bevy_plugin_scene",
    category = Tests,
    summary = "A file defining a `Plugin` whose build spawns UI (in its own folder, or through a system it registers directly or via its `mtds/<plugin>/` delegate) must ship a `*_ui_scene_preview` test whose `Scene::build` adds that plugin.",
    why = "A plugin is the assembly point for a whole screen; its scene preview proves the assembled screen renders.",
    fix = "Add a `*_ui_scene_preview` `#[test]` whose `Scene::build` adds the plugin and runs it through `lele_bevy_preview::run(...)`.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for BevyPluginScene {
    #[atomic_delegate(BevyPluginScene, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
