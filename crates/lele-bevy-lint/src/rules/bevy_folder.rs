use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;
use syn::visit::Visit;

use crate::scan;

pub struct BevyFolder;

#[lele_rule(
    code = "LELEBEVY002",
    name = "bevy_folder",
    category = Layout,
    summary = "A `pub fn` registered with `app.add_systems()` whose parameters read Bevy system types must live in the domain's `__bevy_systems__/` folder; a folder literally named `bevy_systems/` is reported for renaming.",
    why = "Systems are the domain's Bevy edge; keeping them in one dunder folder makes the plugin surface readable.",
    fix = "Move the system into `<domain>/__bevy_systems__/<system>.rs`, re-export it from `__bevy_systems__/mod.rs` only, and register it as `<domain>::bevy_systems::<system>`; a folder literally named `bevy_systems/` is renamed to `__bevy_systems__/` and mounted with `#[path = \"__bevy_systems__/mod.rs\"] pub mod bevy_systems;`.",
    namespace = "bevy",
)]
#[rustfmt::skip]
impl Rule for BevyFolder {
    #[atomic_delegate(BevyFolder, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl BevyFolder {
    pub(crate) fn last_path_ident(ty: &syn::Type) -> Option<String> {
        match ty {
            syn::Type::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
            syn::Type::Reference(r) => Self::last_path_ident(&r.elem),
            _ => None,
        }
    }
}

impl BevyFolder {
    pub(crate) fn is_bevy_system_param(arg: &syn::FnArg) -> bool {
        let syn::FnArg::Typed(pat_type) = arg else {
            return false;
        };
        Self::last_path_ident(&pat_type.ty)
            .is_some_and(|ident| SYSTEM_PARAM_NAMES.contains(&ident.as_str()))
    }
    pub(crate) fn registered_systems(file: &syn::File) -> Vec<String> {
        let mut found = Vec::new();
        {
            let mut collector = scan::RegisteredCollector(&mut found);
            collector.visit_file(file);
        }
        found
    }
}

const SYSTEM_PARAM_NAMES: [&str; 6] = [
    "Res",
    "ResMut",
    "Query",
    "Commands",
    "MessageWriter",
    "MessageReader",
];

// no test_usage necessary
