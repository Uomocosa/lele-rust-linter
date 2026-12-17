use crate::rules;
use crate::traits::Rule;
use crate::BoundaryEntry;
use crate::Category;
use crate::ExampleFile;
use crate::ItemMarker;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;
use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use rule_examples_macro::lele_rule;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::path::Path;
use std::path::PathBuf;

pub struct BoundaryImports;

#[lele_rule(
    code = "LELE033",
    name = "boundary_imports",
    category = Imports,
    summary = "A `[[boundary]]` folder may not use any path from its `cannot_use` list.",
    why = "A boundary marks a pure core; forbidden imports are how I/O and frameworks leak in. Test-only code (`#[cfg(test)]` items, everything nested in them, and `#[test]` fns) may use a path listed in `allow_in_tests`; every `allow_in_tests` entry must also appear in `cannot_use`.",
    fix = "Remove the forbidden import from the boundary folder and pass the needed data in from outside; never edit `lele.toml` to allow it — except a path in `allow_in_tests` inside test-only code.",
    namespace = "lint",
)]
#[rustfmt::skip]
impl Rule for BoundaryImports {
    #[atomic_delegate(BoundaryImports, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

impl BoundaryImports {
    pub(crate) fn forbidden_hit(
        hit: &rules::boundary_imports::PathHit,
        cannot_use: &[String],
    ) -> Option<String> {
        if cannot_use
            .iter()
            .any(|forbidden| Self::matches_hit(forbidden, hit))
        {
            Some(hit.path.clone())
        } else {
            None
        }
    }
    pub(crate) fn forbidden_crate_hit(
        hit: &rules::boundary_imports::PathHit,
        cannot_use: &[String],
    ) -> Option<String> {
        if cannot_use
            .iter()
            .filter(|entry| entry.starts_with("crate::"))
            .any(|forbidden| Self::matches_hit(forbidden, hit))
        {
            Some(hit.path.clone())
        } else {
            None
        }
    }
    pub(crate) fn enter_test_code(depth: &mut usize, attrs: &[syn::Attribute]) -> bool {
        let marks_test_code = attrs
            .iter()
            .any(|attr| ItemMarker(attr).is_cfg_test() || ItemMarker(attr).is_test());
        if marks_test_code {
            *depth = depth.saturating_add(1);
        }
        marks_test_code
    }
    pub(crate) fn leave_test_code(depth: &mut usize, has_entered_test_code: bool) {
        if has_entered_test_code {
            *depth = depth.saturating_sub(1);
        }
    }
    pub(crate) fn item_attrs(item: &syn::Item) -> &[syn::Attribute] {
        match item {
            syn::Item::Const(item) => &item.attrs,
            syn::Item::Enum(item) => &item.attrs,
            syn::Item::ExternCrate(item) => &item.attrs,
            syn::Item::Fn(item) => &item.attrs,
            syn::Item::ForeignMod(item) => &item.attrs,
            syn::Item::Impl(item) => &item.attrs,
            syn::Item::Macro(item) => &item.attrs,
            syn::Item::Mod(item) => &item.attrs,
            syn::Item::Static(item) => &item.attrs,
            syn::Item::Struct(item) => &item.attrs,
            syn::Item::Trait(item) => &item.attrs,
            syn::Item::TraitAlias(item) => &item.attrs,
            syn::Item::Type(item) => &item.attrs,
            syn::Item::Union(item) => &item.attrs,
            syn::Item::Use(item) => &item.attrs,
            _ => &[],
        }
    }
    pub(crate) fn impl_item_attrs(item: &syn::ImplItem) -> &[syn::Attribute] {
        match item {
            syn::ImplItem::Const(item) => &item.attrs,
            syn::ImplItem::Fn(item) => &item.attrs,
            syn::ImplItem::Type(item) => &item.attrs,
            syn::ImplItem::Macro(item) => &item.attrs,
            _ => &[],
        }
    }
    pub(crate) fn trait_item_attrs(item: &syn::TraitItem) -> &[syn::Attribute] {
        match item {
            syn::TraitItem::Const(item) => &item.attrs,
            syn::TraitItem::Fn(item) => &item.attrs,
            syn::TraitItem::Type(item) => &item.attrs,
            syn::TraitItem::Macro(item) => &item.attrs,
            _ => &[],
        }
    }
    pub(crate) fn foreign_item_attrs(item: &syn::ForeignItem) -> &[syn::Attribute] {
        match item {
            syn::ForeignItem::Fn(item) => &item.attrs,
            syn::ForeignItem::Static(item) => &item.attrs,
            syn::ForeignItem::Type(item) => &item.attrs,
            syn::ForeignItem::Macro(item) => &item.attrs,
            _ => &[],
        }
    }
}

impl BoundaryImports {
    pub(crate) fn src_stem_map(project: &Project) -> HashMap<String, BTreeMap<String, PathBuf>> {
        let mut map: HashMap<String, BTreeMap<String, PathBuf>> = HashMap::new();
        for rel in project.parsed_files.keys() {
            let Some(stem) = rel.file_stem().and_then(|stem| stem.to_str()) else {
                continue;
            };
            let root = project.root_name_for_rel(rel);
            let crate_rel = if project.src_index_for_rel(rel) == 0 {
                Path::new("src").join(rel)
            } else {
                rel.clone()
            };
            map.entry(stem.to_string())
                .or_default()
                .insert(root, crate_rel);
        }
        map
    }
}

#[atomic_delegates]
impl BoundaryImports {
    pub(crate) fn is_local(path: &str) -> bool {}
    pub(crate) fn walk_use_tree(
        tree: &syn::UseTree,
        prefix: &mut Vec<String>,
        collector: &mut rules::boundary_imports::UseCollector,
        line: usize,
    ) {
    }
    pub(crate) fn base_prefix(project: &Project, base: &Path) -> PathBuf {}
    pub(crate) fn file_in_boundary(
        project: &Project,
        crate_rel: &Path,
        prefix: &Path,
        folders: &[PathBuf],
        stem_map: &HashMap<String, BTreeMap<String, PathBuf>>,
    ) -> bool {
    }
    pub(crate) fn validate_boundary(boundary: &BoundaryEntry, base: &Path) -> Vec<RuleViolation> {}
    pub(crate) fn collect_file_uses(project: &Project) -> Vec<rules::boundary_imports::FileUse> {}
    pub(crate) fn file_use(
        file: PathBuf,
        crate_rel: PathBuf,
        parsed: &syn::File,
    ) -> rules::boundary_imports::FileUse {
    }
    pub(crate) fn report_uses(
        project: &Project,
        file: &rules::boundary_imports::FileUse,
        boundary: &BoundaryEntry,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn current_module(project: &Project, crate_rel: &Path) -> Vec<String> {}
    pub(crate) fn resolve_local_hit(
        project: &Project,
        crate_rel: &Path,
        hit: &str,
    ) -> Option<String> {
    }
    pub(crate) fn use_violation(
        file: &Path,
        line: usize,
        reported: &str,
        boundary: &BoundaryEntry,
    ) -> RuleViolation {
    }
    pub(crate) fn matches_hit(forbidden: &str, hit: &rules::boundary_imports::PathHit) -> bool {}
    pub(crate) fn expand(raw: &str, aliases: &HashMap<String, String>) -> String {}
}

// no test_usage necessary
