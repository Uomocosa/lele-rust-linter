use crate::rules;
use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::collections::HashSet;

pub struct RootReexport;

#[lele_rule(
    code = "LELE015",
    name = "root_reexport",
    category = Imports,
    summary = "A public type in a crate-root file is re-exported from `lib.rs` (`pub use meters::Meters;`); a root fn file is a private `mod` plus `pub use`.",
    why = "Root items are used as `crate::Meters`, never `crate::meters::Meters`.",
    fix = "In `lib.rs`, declare the root file as a private `mod meters;` and re-export its item with `pub use meters::Meters;`.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for RootReexport {
    #[atomic_delegate(RootReexport, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl RootReexport {
    pub(crate) fn public_modules(lib: &syn::File) -> HashSet<String> {}
    pub(crate) fn missing_fn_flatten(stem: &str, file: &syn::File, lib: &syn::File) -> Vec<String> {
    }
    pub(crate) fn missing_reexports(
        stem: &str,
        file: &syn::File,
        reexported: &HashSet<(String, String)>,
    ) -> Vec<rules::root_reexport::MissingReexport> {
    }
    pub(crate) fn root_reexports(lib: &syn::File) -> HashSet<(String, String)> {}
}

// no test_usage necessary
