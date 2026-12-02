use crate::common;
use crate::rules;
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
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::path::Path;

pub struct AtomicFile;

impl AtomicFile {
    pub const NAME: &'static str = "atomic_file";
    pub const CODE: &'static str = "LELECORE001";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Layout,
        summary: "One public (`pub` or `pub(crate)`) item per file, and the file is named after it (`guest.rs` holds `pub struct Guest`). Files under `__bevy_systems__/` are exempt from method-file inference (a Bevy system file may start with a type's stem).",
        why: "A file name tells you exactly what is inside; finding code means finding a file, and every unit gets its own test.",
        fix: "Give each extra public item its own file named after it (`pub struct Guest` → `guest.rs`), or rename the file to match its single item; then update the `mod`/`pub use` lines. Companions of the file's main type may stay when `companion_colocation` is active for the folder. An exported `macro_rules!` (`#[macro_export]` or re-exported with `pub`/`pub(crate) use` in the same file) counts as a public item named after the macro: a file named after that macro passes the filename check, while its other public items are still reported here. A macro named after the file (snake_case) beside the file's same-named primary type is that item's companion and is not reported as a second public item.",
        bad: rule_examples!("atomic_file/bad"),
        good: rule_examples!("atomic_file/good"),
    };
}

#[rustfmt::skip]
impl Rule for AtomicFile {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    #[atomic_delegate(AtomicFile, Rule)]
    fn relations(&self) -> &'static [RuleRelation] {}
    #[atomic_delegate(AtomicFile, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl AtomicFile {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(AtomicFile));
    }
}

#[atomic_delegates]
impl AtomicFile {
    pub(crate) fn known_type_stems(project: &Project) -> HashSet<String> {}
    pub(crate) fn check_atomic_file(
        file: &syn::File,
        rel_path: &Path,
        project: &Project,
        known_stems: &HashSet<String>,
        companions: Option<&BTreeSet<String>>,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_delegate_shape(
        rel_path: &Path,
        file: &syn::File,
        project: &Project,
        known_stems: &HashSet<String>,
        declared: &BTreeMap<String, common::DeclaredType>,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_fn_file_purity(
        file: &syn::File,
        file_stem: &str,
        rel_path: &Path,
        project: &Project,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn collect_pub_items(file: &syn::File) -> Vec<rules::atomic_file::PubItem> {}
    pub(crate) fn is_companion_item(
        primary: &rules::atomic_file::PubItem,
        extra: &rules::atomic_file::PubItem,
        file_stem: &str,
    ) -> bool {
    }
    pub(crate) fn is_exported_macro(mac: &syn::ItemMacro, file: &syn::File) -> bool {}
    pub(crate) fn check_filename_match(
        name: &str,
        file_stem: &str,
        rel_path: &Path,
        project: &Project,
        known_stems: &HashSet<String>,
    ) -> Vec<RuleViolation> {
    }
}

// no test_usage necessary
