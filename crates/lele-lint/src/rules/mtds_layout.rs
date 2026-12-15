use crate::common;
use crate::traits::Rule;
use crate::Category;
use crate::Entry;
use crate::ExampleFile;
use crate::ImplItemGroup;
use crate::ModuleInfoMap;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use lele_snake_case::traits::ToLeleSnakeCase;
use lele_snake_case::DelegateFile;
use rule_examples_macro::lele_rule;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::path::Path;

const RESERVED_DELEGATE_METHODS: &[&str] = &["new"];

pub struct MtdsLayout;

#[lele_rule(
    code = "LELECORE009",
    name = "mtds",
    category = Delegates,
    summary = "Each hand-written method of an impl block (inherent or trait; `impl Default` and methods listed in `[[inline_trait_methods]]` are exempt) has one of four kinds, and each kind has its home: a one-liner (one statement that rustfmt prints on one line) sits in a `#[rustfmt::skip]` block; a single simple `match`/`if`/loop, or a method of 2 or 3 statements, sits in a plain `impl` block; anything else (a statement rustfmt breaks over several lines, a `match`/`if`/loop whose branches do more than one thing, more than 3 statements) lives in `mtds/`. Every `#[atomic_delegates]` shell has a body at `mtds/<type>/<method>.rs` with `pub fn <method>` and its own `test_usage` (or a final `// no test_usage necessary`); a body file holds only `use` lines, private `const`s, `pub fn <method>` and `#[cfg(test)] mod tests`, and is a private module (`mod`, never `pub mod` or `pub use`). A leftover crate-root `methods/` or `__methods__/` body folder is reported for renaming. Method shells are declared in one `#[atomic_delegates]` impl block per `impl_item_order` group — constructor shells, `pub` shells, `pub(crate)` shells — and no block mixes groups; `new` is never delegated. A trait method listed in `[[inline_trait_methods]]` (trait path plus method names, with a reason) keeps its body inline in the trait impl: it is not delegated to `mtds/`, it has no `#[atomic_delegate]` or `#[atomic_delegates]` annotation, its body is not empty, and it is not a single call to a delegate shell of the same type; each listed entry needs a reason, at least one method, and no method named twice.",
    why = "rustfmt is the judge of layout: a long chain typed on one line under `#[rustfmt::skip]` is not a one-liner. The `mtds/` folder (mounted as the `crate::mtds` module) hides bodies until you need them; the type file stays a short list of what the type can do, and method bodies are reached only through the type's methods, so callers can't depend on the file layout. `mtds/` holds bodies of the functions `src/` declares and nothing else; a helper or type there is machinery nobody finds from the type, so it becomes a `pub(crate)` method or type in `src/`. The macro wires each shell to `mtds/<type>/<method>.rs`; one block per `impl_item_order` group lets hand-written impls sit between the type's shell blocks, in the order `impl_item_order` wants: constructors, then trait impls, then `pub` fns. Some traits are called by a framework that expects the method in the impl itself; Bevy's `Plugin::build` is the usual case, and a body that only forwards to an inherent shell hides the wiring the framework reads. The reason is recorded in the config so the exception is a decision, not an accident.",
    fix = "Write one-liners on one line in a `#[rustfmt::skip]` impl block. In a trait impl that mixes one-liners with multi-line methods, add `#[rustfmt::skip]` to the one-liner method itself. Keep real constructors inline in a skip-free `impl` block: do not delegate them or add `#[rustfmt::skip]` (LELE018). Write a single simple `match`/`if`/loop, or a method of 2 or 3 statements, in a plain `impl` block so rustfmt formats it. Move anything else (a statement rustfmt prints over several lines, a `match`/`if`/loop whose branches do more than one thing, more than 3 statements) behind an empty shell in the type's `#[atomic_delegates]` block, with its body at `mtds/<type>/<method>.rs` (a trait method's file is named by its trait-prefixed stem, e.g. `rule_check.rs`) as `pub fn <method>` (the receiver becomes the first argument) with a `test_usage` test, then run `lele-lint --sync-methods <crate>` to update the `mtds/` `mod.rs` indexes. If a delegate body is a single one-line statement, do not create the file: write the method inline in a `#[rustfmt::skip]` impl block, then delete the file; if it is a single simple `match`/`if`/loop, write it inline in a plain `impl` block (rustfmt formats it), then delete the file. Never pad a body or change a signature to keep a delegate file. Method files: declare with plain `mod`, never `pub mod`, and remove any `pub use` of them; move every helper fn, type or impl out of a method file into `src/` as a `pub(crate)` method or type of the type it serves, leaving only `use` lines, private `const`s, `pub fn <method>` and its tests. To rename a stale root-level `methods/` folder: `git mv methods mtds` and update the `#[path]` mount to `#[path = \"../mtds/mod.rs\"]`. Same for a stale `__methods__/` folder: `git mv __methods__ mtds` and update the same `#[path]` mount. Exemption: a crate listed in `[[rules.lint.mtds.exempt]]` (the entry is the user's decision, never yours; it needs a reason and an existing crate path) may keep anything-else methods in a plain `impl` block; justified only when the crate cannot depend on `atomic-delegate-macros`, which is the case for `lele-snake-case`. Split empty-bodied shells by their `impl_item_order` group into one `#[atomic_delegates] impl <Type>` block per group (constructor shells, `pub` shells, `pub(crate)` shells), keep hand-written methods in a plain block, and never delegate `new`. Write a listed trait method's body inline in the trait impl and delete its `mtds/<type>/<file>.rs` body; remove any `#[atomic_delegate]` on the method and any `#[atomic_delegates]` on the impl block; only the user adds or changes `[[inline_trait_methods]]` entries, and a trait path matches an impl when the last segments agree (`bevy::app::Plugin` matches `impl Plugin` and `impl bevy::prelude::Plugin`, and `impl other::Plugin` does not).",
)]
#[rustfmt::skip]
impl Rule for MtdsLayout {
    #[atomic_delegate(MtdsLayout, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl MtdsLayout {
    pub(crate) fn is_index_file(rel: &Path) -> bool {
        Self::file_stem(rel).is_some_and(|stem| stem == "mod")
    }
    pub(crate) fn is_reserved(ident: &syn::Ident) -> bool {
        RESERVED_DELEGATE_METHODS.contains(&ident.to_string().as_str())
    }
}

impl MtdsLayout {
    pub(crate) fn mirror_names(
        project: &Project,
        primary: &str,
        trait_ident: Option<&str>,
        idents: &[&syn::Ident],
    ) -> Vec<String> {
        let root = project.methods_root_name();
        idents
            .iter()
            .map(|ident| {
                let stem = DelegateFile::stem(trait_ident, &ident.to_string(), "");
                format!("{root}/{}/{stem}.rs", primary.to_snake_case())
            })
            .collect()
    }
}

#[atomic_delegates]
impl MtdsLayout {
    pub(crate) fn has_any_method(impl_block: &syn::ItemImpl) -> bool {}
    pub(crate) fn names_str(idents: &[&syn::Ident]) -> String {}
    pub(crate) fn is_one_line_body(method: &syn::ImplItemFn) -> bool {}
    pub(crate) fn is_no_delegates_crate(project: &Project) -> bool {}
    pub(crate) fn no_delegates_violations(project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn plain_block_violations(
        project: &Project,
        rel_path: &Path,
        impl_block: &syn::ItemImpl,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn atomic_delegates_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn defines_pub_fn(file: &syn::File, name: &str) -> bool {}
    pub(crate) fn pub_fn_block<'a>(file: &'a syn::File, name: &str) -> Option<&'a syn::Block> {}
    pub(crate) fn parent_dir(rel: &Path) -> Option<String> {}
    pub(crate) fn file_stem(rel: &Path) -> Option<String> {}
    pub(crate) fn file_violation(project: &Project, rel: &Path, message: String) -> RuleViolation {}
    pub(crate) fn read_methods_file(project: &Project, rel: &Path) -> Option<String> {}
    pub(crate) fn check_body(
        project: &Project,
        type_snake: &str,
        method: &str,
        rel: &Path,
        file: &syn::File,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_type_index(
        project: &Project,
        type_snake: &str,
        declared_type: &common::DeclaredType,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_type_indexes(
        project: &Project,
        shell_roots: &BTreeMap<(String, String), BTreeSet<String>>,
        type_snake: &str,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_orphans(
        project: &Project,
        declared: &BTreeMap<String, common::DeclaredType>,
        shell_roots: &BTreeMap<(String, String), BTreeSet<String>>,
        multi: bool,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn wrong_root_message(
        project: &Project,
        rel: &Path,
        actual_root: Option<&String>,
        type_snake: &str,
        expected: Option<&BTreeSet<String>>,
    ) -> String {
    }
    pub(crate) fn check_root_index(
        project: &Project,
        declared: &BTreeMap<String, common::DeclaredType>,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_root_indexes(
        project: &Project,
        declared: &BTreeMap<String, common::DeclaredType>,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_duplicates(project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn check_root_collisions(project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn check_stale_methods_folder(project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn methods_layout_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn methods_are_delegates_rule_check(&self, project: &Project) -> Vec<RuleViolation> {
    }
    pub(crate) fn is_actually_method_file(
        file_name: &str,
        parent_dir: &str,
        project: &Project,
    ) -> bool {
    }
    pub(crate) fn group_entries_by_parent_dir(
        entries: &[Entry],
    ) -> std::collections::BTreeMap<String, Vec<String>> {
    }
    pub(crate) fn collect_struct_names(
        file_names: &[String],
        parent_dir: &str,
        project: &Project,
    ) -> HashSet<String> {
    }
    pub(crate) fn declared_as_pub_mod(
        module_info: &ModuleInfoMap,
        parent_dir: &str,
        mod_name: &str,
    ) -> Option<std::path::PathBuf> {
    }
    pub(crate) fn reexported_in_pub_use(
        module_info: &ModuleInfoMap,
        parent_dir: &str,
        mod_name: &str,
    ) -> Option<std::path::PathBuf> {
    }
    pub(crate) fn method_visibility_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn annotated_inherent_blocks(
        file: &syn::File,
        primary: &str,
        group: ImplItemGroup,
    ) -> usize {
    }
    pub(crate) fn has_fn(impl_block: &syn::ItemImpl) -> bool {}
    pub(crate) fn migratable_idents(impl_block: &syn::ItemImpl) -> Vec<&syn::Ident> {}
    pub(crate) fn real_idents(impl_block: &syn::ItemImpl) -> Vec<&syn::Ident> {}
    pub(crate) fn fn_methods(impl_block: &syn::ItemImpl) -> Vec<&syn::ImplItemFn> {}
    pub(crate) fn check_delegated_methods(
        project: &Project,
        rel_path: &Path,
        primary: &str,
        impl_block: &syn::ItemImpl,
        seen: &mut HashSet<String>,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn check_fn_shells(
        project: &Project,
        rel_path: &Path,
        primary: &str,
        impl_block: &syn::ItemImpl,
        seen: &mut HashSet<String>,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn all_methods_are_real_reserved(impl_block: &syn::ItemImpl) -> bool {}
    pub(crate) fn shell_order_groups(impl_block: &syn::ItemImpl) -> Vec<ImplItemGroup> {}
    pub(crate) fn delegate_macro_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn listed_methods(project: &Project, impl_block: &syn::ItemImpl) -> Vec<String> {}
    pub(crate) fn without_listed_methods(
        project: &Project,
        impl_block: &syn::ItemImpl,
    ) -> syn::ItemImpl {
    }
    pub(crate) fn trait_path_matches(trait_path: &str, impl_trait: &syn::Path) -> bool {}
    pub(crate) fn impl_block_violations(
        project: &Project,
        rel_path: &Path,
        file: &syn::File,
        impl_block: &syn::ItemImpl,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn called_shell_file(
        project: &Project,
        file: &syn::File,
        impl_block: &syn::ItemImpl,
        method: &syn::ImplItemFn,
    ) -> Option<String> {
    }
    pub(crate) fn config_violations(project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn inline_trait_methods_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
