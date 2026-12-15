use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleRelation;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::rule_examples;
use std::collections::BTreeSet;
use std::path::Path;

pub struct NoFreeFunctions;

impl NoFreeFunctions {
    pub const NAME: &'static str = "no_free_functions";
    pub const CODE: &'static str = "LELECORE016";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Delegates,
        summary: "A `pub`/`pub(crate)` top-level `fn` in `src/` must be a method of a type: its owner is the first argument's type or the return type; body in `mtds/<type>/<method>.rs` — where the body goes is decided by the `mtds` rule when it is enabled. `__bevy_systems__/`, `__basic__/`, `main.rs`, `build.rs` and `[[entry_points]]` are exempt. Paths in lele.toml are relative to the directory that holds that lele.toml.",
        why: "`src/` lists types; the `#[atomic_delegates]` block of each type says what it can do. A free function hides which type it works on, so nobody finds it from the type.",
        fix: "Make the fn a method of its owner (the first argument's type, else the return type; wrap the argument in a newtype if neither is a crate type): add an empty shell to the owner's `#[atomic_delegates]` block — where the body goes is decided by the `mtds` rule when it is enabled (with it on: body in `mtds/<owner>/<fn>.rs`, then run `lele-lint --sync-methods`). A real process entry point needs a `[[entry_points]]` entry, which is the user's call; its `file` is relative to the lele.toml that holds it.",
        bad: rule_examples!("no_free_functions/bad"),
        good: rule_examples!("no_free_functions/good"),
    };
}

#[rustfmt::skip]
impl Rule for NoFreeFunctions {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    #[atomic_delegate(NoFreeFunctions, Rule)]
    fn relations(&self) -> &'static [RuleRelation] {}
    #[atomic_delegate(NoFreeFunctions, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl NoFreeFunctions {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(NoFreeFunctions));
    }
}

#[atomic_delegates]
impl NoFreeFunctions {
    pub(crate) fn local_type_names(project: &Project) -> BTreeSet<String> {}
    pub(crate) fn is_exempt_file(rel_path: &Path, project: &Project) -> bool {}
    pub(crate) fn owner_hint(
        project: &Project,
        sig: &syn::Signature,
        local_types: &BTreeSet<String>,
    ) -> String {
    }
}

// no test_usage necessary
