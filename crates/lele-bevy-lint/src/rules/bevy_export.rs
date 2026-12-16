use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct BevyExport;

#[lele_rule(
    code = "LELEBEVY001",
    name = "bevy_export",
    category = Layout,
    summary = "A domain never re-exports its `bevy_systems` items (any file, `lib.rs` included); callers write `domain::bevy_systems::system`.",
    why = "Consumers reach systems as `domain::bevy_systems::system`, so the folder is always visible in the path. Detection is shared with lele-lint's `dunder_module_name` (which reports the `traits` mounts), so each re-export is reported once.",
    fix = "Delete every `pub use`/`pub(crate) use` whose path goes through `bevy_systems` and make callers write `<domain>::bevy_systems::<system>`; keep the `pub use` inside `__bevy_systems__/mod.rs`.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for BevyExport {
    #[atomic_delegate(BevyExport, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
