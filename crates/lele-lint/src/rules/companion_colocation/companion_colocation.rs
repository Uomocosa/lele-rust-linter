use crate::traits::Rule;
use crate::Category;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::rule_examples;

pub struct CompanionColocation;

impl CompanionColocation {
    pub const NAME: &'static str = "companion_colocation";
    pub const CODE: &'static str = "LELE048";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Layout,
        summary: "A type whose only user (workspace-wide) is one same-crate type lives in that user's file; a companion that gains a second user moves back out. Only files under the listed `folders` are checked, and both files must be inside.",
        why: "One public item per file keeps lookup by name working; the companion is the one exception — a type used by exactly one same-crate type belongs with its user, ordered depth-first: field mentions first, then companions mentioned only in method signatures, each companion followed by its own companions in the same way, re-exported from the folder. A `[workspace]` above the crate makes the user count workspace-wide; without one the count is single-crate.",
        fix: "Move a sole-user type into its user's file (companions are ordered depth-first: the user's field-mention order first, then companions mentioned only in its method signatures in first-appearance order in the inherent impl in the host file, each companion followed by its own companions the same way; public companions are re-exported from the folder `mod.rs`); split a companion with a second user out to its own file. A delegate body in the configured methods folder (`mtds/<type>/<method>.rs`) whose first parameter's type is the host (`&Host`, `&mut Host` or `Host`) counts as the host using the type, not as a non-type user; every other free function is a non-type user and disqualifies companionship. Users in other workspace members count as extra users; an ambiguous same-name use whose crate cannot be resolved also counts, so a collision can request a split but never a move. A `[rules.lint.companion_colocation]` entry (`folders`, `level`, no `mode`) lists the active folders.",
        bad: rule_examples!("companion_colocation/bad"),
        good: rule_examples!("companion_colocation/good"),
    };
}

#[rustfmt::skip]
impl Rule for CompanionColocation {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    #[atomic_delegate(CompanionColocation, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl CompanionColocation {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(CompanionColocation));
    }
}

#[atomic_delegates]
impl CompanionColocation {
    pub(crate) fn expected_order(
        host_file: &syn::File,
        host: &str,
        present: &[String],
    ) -> Vec<String> {
    }
    pub(crate) fn missing_reexports(folder_mod: &syn::File, companions: &[String]) -> Vec<String> {}
}

// no test_usage necessary
