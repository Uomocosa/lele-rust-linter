use std::collections::HashMap;

use syn::spanned::Spanned;

use crate::common;
use crate::rules;
use crate::ImplBlock;
use crate::ImplItemGroup;
use crate::ImplMethod;
use crate::ItemMarker;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(
    _self: &rules::impl_item_order::ImplItemOrder,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for (rel_path, file) in &project.parsed_files {
        if let Some(primary) = rel_path
            .file_stem()
            .and_then(|s| s.to_str())
            .and_then(|stem| common::SourceFile(file).primary_type_name(stem))
        {
            for group in [
                ImplItemGroup::Constructor,
                ImplItemGroup::PubFn,
                ImplItemGroup::CrateFn,
            ] {
                let blocks = rules::impl_item_order::ImplItemOrder::annotated_inherent_blocks(
                    file, &primary, group,
                );
                if blocks > 1 {
                    violations.push(RuleViolation::from_file(project.absolute_src_path(rel_path), rules::impl_item_order::ImplItemOrder::CODE, format!(
                            "type `{primary}` has {blocks} `#[atomic_delegates]` impl blocks with {group} shells — merge into one block per `impl_item_order` group",
                        )));
                }
            }
            for item in &file.items {
                let syn::Item::Impl(block) = item else {
                    continue;
                };
                if block.trait_.is_some()
                    || block
                        .attrs
                        .iter()
                        .any(|attr| ItemMarker(attr).is_cfg_test())
                    || !block
                        .attrs
                        .iter()
                        .any(|attr| ItemMarker(attr).is_atomic_delegates())
                    || ImplBlock(block).self_type_last().as_deref() != Some(primary.as_str())
                {
                    continue;
                }
                let groups = rules::impl_item_order::ImplItemOrder::shell_order_groups(block);
                if groups.len() > 1 {
                    let names = groups
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    violations.push(RuleViolation::from_file(project.absolute_src_path(rel_path), rules::impl_item_order::ImplItemOrder::CODE, format!(
                            "the `#[atomic_delegates]` impl for `{primary}` holds {names} shells in one block — split into one block per `impl_item_order` group"
                        )));
                }
            }
        }
        let mut furthest_by_type: HashMap<String, (ImplItemGroup, String)> = HashMap::new();
        let mut place = |type_name: &str, group: ImplItemGroup, label: String, line: usize| {
            match furthest_by_type.get(type_name) {
                Some((furthest_group, furthest_label)) if group < *furthest_group => {
                    violations.push(RuleViolation::from_site(
                        project.absolute_src_path(rel_path),
                        line,
                        0,
                        rules::impl_item_order::ImplItemOrder::CODE,
                        format!(
                            "`{label}` ({group}) comes after `{furthest_label}` ({furthest_group}) — order a type's impls as: `impl Default`, constructors, trait impls, `pub` fns, `pub(crate)` fns"
                        ),
                    ));
                }
                _ => {
                    furthest_by_type.insert(type_name.to_string(), (group, label));
                }
            }
        };
        for item in &file.items {
            let syn::Item::Impl(block) = item else {
                continue;
            };
            if block
                .attrs
                .iter()
                .any(|attr| ItemMarker(attr).is_cfg_test())
            {
                continue;
            }
            let Some(type_name) = ImplBlock(block).self_type_last() else {
                continue;
            };
            if let Some((_, path, _)) = &block.trait_ {
                let trait_name = path
                    .segments
                    .last()
                    .map(|segment| segment.ident.to_string())
                    .unwrap_or_default();
                let group = match trait_name.as_str() {
                    "Default" => ImplItemGroup::DefaultImpl,
                    "From" | "TryFrom" | "FromStr" => ImplItemGroup::Constructor,
                    _ => ImplItemGroup::TraitImpl,
                };
                place(
                    &type_name,
                    group,
                    format!("impl {trait_name}"),
                    block.impl_token.span.start().line,
                );
                continue;
            }
            for impl_item in &block.items {
                let syn::ImplItem::Fn(method) = impl_item else {
                    continue;
                };
                let group = ImplMethod(method).order_group();
                place(
                    &type_name,
                    group,
                    format!("fn {}", method.sig.ident),
                    method.sig.fn_token.span().start().line,
                );
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::rule_check;
    use crate::rules::impl_item_order::ImplItemOrder;
    use crate::Project;

    #[test]
    fn test_usage() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("round.rs"),
            syn::parse_str(
                "impl Default for Round {} impl Round { pub fn new() -> Self {} } impl Display for Round {} impl Round { pub fn a(&self) {} pub(crate) fn b() {} pub fn c(&self) {} } impl From<u8> for Round {} impl Other { pub(crate) fn d() {} pub fn e() {} }",
            )
            .unwrap(),
        );
        let messages: Vec<String> = rule_check(&ImplItemOrder, &project)
            .into_iter()
            .map(|v| v.message)
            .collect();
        assert_eq!(messages.len(), 3);
        assert!(messages
            .iter()
            .any(|m| m.starts_with("`fn c` (`pub` fn) comes after `fn b`")));
        assert!(messages
            .iter()
            .any(|m| m.starts_with("`impl From` (constructor) comes after `fn b`")));
        assert!(messages
            .iter()
            .any(|m| m.starts_with("`fn e` (`pub` fn) comes after `fn d`")));
    }

    #[test]
    fn test_usage_one_block_per_group_is_clean() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn load() -> Self {} }\n#[atomic_delegates]\nimpl Foo { pub fn run(&self) {} }\n#[atomic_delegates]\nimpl Foo { pub(crate) fn step(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&ImplItemOrder, &project);
        assert!(!violations
            .iter()
            .any(|d| d.message.contains("merge into one block")));
        assert!(!violations
            .iter()
            .any(|d| d.message.contains("one block per `impl_item_order` group")));
    }

    #[test]
    fn test_usage_flags_mixed_group_block() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn load() -> Self {} pub fn stop(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&ImplItemOrder, &project);
        let mixed = violations
            .iter()
            .find(|d| d.message.contains(
                "holds constructor, `pub` fn shells in one block — split into one block per `impl_item_order` group",
            ))
            .expect("mixed-group diagnostic");
        assert_eq!(mixed.code, ImplItemOrder::CODE);
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn stop(&self) {} pub(crate) fn step(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&ImplItemOrder, &project);
        let mixed = violations
            .iter()
            .find(|d| d.message.contains(
                "holds `pub` fn, `pub(crate)` fn shells in one block — split into one block per `impl_item_order` group",
            ))
            .expect("mixed-group diagnostic");
        assert_eq!(mixed.code, ImplItemOrder::CODE);
    }

    #[test]
    fn test_usage_flags_multiple_annotated_inherent_blocks() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn run(&self) {} }\n#[atomic_delegates]\nimpl Foo { pub fn stop(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&ImplItemOrder, &project);
        let merged = violations
            .iter()
            .find(|d| d.message.contains("merge into one block"))
            .expect("merge diagnostic");
        assert_eq!(merged.code, ImplItemOrder::CODE);
    }

    #[test]
    fn test_usage_single_annotated_block_is_clean() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn run(&self) {} pub fn stop(&self) {} }\n",
            )
            .unwrap(),
        );
        assert!(!rule_check(&ImplItemOrder, &project)
            .iter()
            .any(|d| d.message.contains("merge into one block")));
    }
}
