use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::path::Path;

pub struct NoCrossDomainReexport;

#[lele_rule(
    code = "LELE005",
    name = "no_cross_domain_reexport",
    category = Imports,
    summary = "A `mod.rs` re-exports only items from its own folder; cross-domain re-exports go in `lib.rs`.",
    why = "Each domain's `mod.rs` then describes only that domain, and the crate's public surface is in one file.",
    fix = "Delete the `pub use` of another domain's item from this `mod.rs` and add it to `lib.rs` instead. A `[[prelude]]` entry (`path`, `reason`) allows exactly that dir's `mod.rs` to hold only `pub use` lines.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for NoCrossDomainReexport {
    #[atomic_delegate(NoCrossDomainReexport, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl NoCrossDomainReexport {
    pub(crate) fn own_domain_of(mod_rs_path: &Path) -> String {}
    pub(crate) fn is_listed_prelude(project: &Project, mod_rs_path: &Path) -> bool {}
    pub(crate) fn reexport_target_domain(segments: &[String]) -> Option<String> {}
}

// no test_usage necessary
