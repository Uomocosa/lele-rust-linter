use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;

pub struct ModRsPurity;

#[lele_rule(
    code = "LELE023",
    name = "mod_rs_purity",
    category = Layout,
    summary = "`mod.rs` holds only `mod`/`pub mod` declarations and `pub use` re-exports.",
    why = "`mod.rs` is the folder's table of contents; logic hidden there is logic nobody looks for.",
    fix = "Move every item that is not `mod`, `pub mod` or `pub use` out of `mod.rs` into its own atomic file, and re-export it from `mod.rs`.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for ModRsPurity {
    #[atomic_delegate(ModRsPurity, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl ModRsPurity {
    pub(crate) fn violation_message(item: &syn::Item) -> Option<String> {}
    pub(crate) fn named_message(kind: &str, name: &str, vis: &syn::Visibility) -> String {}
}

// no test_usage necessary
