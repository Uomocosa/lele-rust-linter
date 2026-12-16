use crate::traits::Rule;
use crate::Category;
use crate::DunderPath;
use crate::ExampleFile;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use crate::Visibility;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::path::Path;
use syn::spanned::Spanned;

#[path = "imports/__basic__/mod.rs"]
mod basic;
pub(crate) mod crate_path_visitor;
pub(crate) mod super_path_visitor;
pub(crate) use basic::structs::CratePathHit;
pub(crate) use basic::structs::SuperPathHit;
pub(crate) use crate_path_visitor::CratePathVisitor;
pub(crate) use super_path_visitor::SuperPathVisitor;

pub struct Imports;

#[lele_rule(
    code = "LELE016",
    name = "imports",
    category = Imports,
    summary = "Import the domain, not the item: `use crate::stock;` then `stock::Item`. `super::` is allowed only inside `#[cfg(test)]`; production code imports the domain (`use crate::stock;`). `crate::` appears only in `use` items (outside `lib.rs`/`main.rs`).",
    why = "The domain prefix at every use site says where a name comes from, so names never need to be unique crate-wide. `super::` paths break when files move; domain paths read the same from every file. All cross-domain dependencies of a file are then visible in its `use` lines at the top.",
    fix = "Import the domain, not the item: `use crate::stock;` at the top, then write `stock::Item` at each use site. Re-exports (`pub`/`pub(crate) use`, with or without cfg attributes) are exempt. A `[[glob_import]]` entry (`module`, `folders`, `reason`) allows exactly `use crate::<module>::*;` in the listed folders. Replace `super::x` with the domain path: add `use crate::<domain>;` and write `<domain>::x`. Move each `crate::a::B` used in the body into a `use` line at the top of the file and use the short name.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for Imports {
    #[atomic_delegate(Imports, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[rustfmt::skip]
impl Imports {
    pub(crate) fn is_pub_use(item_use: &syn::ItemUse) -> bool { Visibility(&item_use.vis).is_exposed() }
    pub(crate) fn find_use_line(item_use: &syn::ItemUse) -> usize { item_use.span().start().line }
    pub(crate) fn starts_with_super(tree: &syn::UseTree) -> bool { matches!(tree, syn::UseTree::Path(path) if path.ident == "super") }
}

impl Imports {
    pub(crate) fn use_tree_string(tree: &syn::UseTree) -> String {
        match tree {
            syn::UseTree::Path(path) => {
                format!("{}::{}", path.ident, Self::use_tree_string(&path.tree))
            }
            syn::UseTree::Name(name) => name.ident.to_string(),
            syn::UseTree::Rename(rename) => format!("{} as {}", rename.ident, rename.rename),
            syn::UseTree::Glob(_) => "*".to_string(),
            syn::UseTree::Group(_) => "{...}".to_string(),
        }
    }
}

#[atomic_delegates]
impl Imports {
    pub(crate) fn collect_use_segments(tree: &syn::UseTree) -> Vec<String> {}
    pub(crate) fn check_import(
        item_use: &syn::ItemUse,
        dunder_paths: &[DunderPath],
    ) -> Option<String> {
    }
    pub(crate) fn is_exempt_glob(
        item_use: &syn::ItemUse,
        project: &Project,
        rel_path: &Path,
    ) -> bool {
    }
    pub(crate) fn generic_suggestion() -> (String, String) {}
    pub(crate) fn suggestion(rel_path: &Path, hit: &str) -> (String, String) {}
    pub(crate) fn no_super_imports_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
    pub(crate) fn no_crate_paths_rule_check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
