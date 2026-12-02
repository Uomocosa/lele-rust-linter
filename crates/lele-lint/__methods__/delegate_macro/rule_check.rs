use std::collections::HashSet;

use crate::common;
use crate::rules;
use crate::ImplBlock;
use crate::ImplItemGroup;
use crate::ItemMarker;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(
    _self: &rules::delegate_macro::DelegateMacro,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for (rel_path, file) in &project.parsed_files {
        let Some(stem) = rel_path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let Some(primary) = common::SourceFile(file).primary_type_name(stem) else {
            continue;
        };
        for group in [
            ImplItemGroup::Constructor,
            ImplItemGroup::PubFn,
            ImplItemGroup::CrateFn,
        ] {
            let blocks = rules::delegate_macro::DelegateMacro::annotated_inherent_blocks(
                file, &primary, group,
            );
            if blocks > 1 {
                violations.push(RuleViolation::from_file(project.absolute_src_path(rel_path), rules::delegate_macro::DelegateMacro::CODE, format!(
                        "type `{primary}` has {blocks} `#[atomic_delegates]` impl blocks with {group} shells — merge into one block per `impl_item_order` group",
                    )));
            }
        }
        let mut seen: HashSet<String> = HashSet::new();
        for item in &file.items {
            let syn::Item::Impl(impl_block) = item else {
                continue;
            };
            if impl_block
                .attrs
                .iter()
                .any(|attr| ItemMarker(attr).is_cfg_test())
            {
                continue;
            }
            if impl_block.trait_.is_some() {
                if ImplBlock(impl_block).self_type_last().as_deref() != Some(primary.as_str()) {
                    continue;
                }
                if impl_block
                    .attrs
                    .iter()
                    .any(|attr| ItemMarker(attr).is_atomic_delegates())
                {
                    violations.extend(
                        rules::delegate_macro::DelegateMacro::check_delegated_methods(
                            project, rel_path, &primary, impl_block, &mut seen,
                        ),
                    );
                    continue;
                }
                violations.extend(rules::delegate_macro::DelegateMacro::check_fn_shells(
                    project, rel_path, &primary, impl_block, &mut seen,
                ));
                let owned_block =
                    rules::inline_trait_methods::InlineTraitMethods::without_listed_methods(
                        project, impl_block,
                    );
                let migratable =
                    rules::delegate_macro::DelegateMacro::migratable_idents(&owned_block);
                if migratable.is_empty() {
                    continue;
                }
                let trait_name = ImplBlock(impl_block).trait_ident().unwrap_or_default();
                let mirrors = rules::delegate_macro::DelegateMacro::mirror_names(
                    project,
                    &primary,
                    Some(trait_name.as_str()),
                    &migratable,
                )
                .join(", ");
                violations.push(RuleViolation::from_file(project.absolute_src_path(rel_path), rules::delegate_macro::DelegateMacro::CODE, format!(
                        "trait impl for `{primary}` has unannotated shells — annotate each with `#[atomic_delegate({primary}, {trait_name})]` or the whole block with `#[atomic_delegates]`; empty each shell body and move it to {mirrors} (one `pub fn` + `test_usage` per file)"
                    )));
                continue;
            }
            if ImplBlock(impl_block).self_type_last().as_deref() != Some(primary.as_str()) {
                continue;
            }
            if !rules::delegate_macro::DelegateMacro::has_fn(impl_block) {
                continue;
            }

            if impl_block
                .attrs
                .iter()
                .any(|attr| ItemMarker(attr).is_atomic_delegates())
            {
                let groups = rules::delegate_macro::DelegateMacro::shell_order_groups(impl_block);
                if groups.len() > 1 {
                    let names = groups
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    violations.push(RuleViolation::from_file(project.absolute_src_path(rel_path), rules::delegate_macro::DelegateMacro::CODE, format!(
                            "the `#[atomic_delegates]` impl for `{primary}` holds {names} shells in one block — split into one block per `impl_item_order` group"
                        )));
                    continue;
                }
                violations.extend(
                    rules::delegate_macro::DelegateMacro::check_delegated_methods(
                        project, rel_path, &primary, impl_block, &mut seen,
                    ),
                );
                continue;
            }

            violations.extend(rules::delegate_macro::DelegateMacro::check_fn_shells(
                project, rel_path, &primary, impl_block, &mut seen,
            ));

            if rules::delegate_macro::DelegateMacro::all_methods_are_real_reserved(impl_block) {
                continue;
            }
            let migratable = rules::delegate_macro::DelegateMacro::migratable_idents(impl_block);
            if migratable.is_empty() {
                continue;
            }
            let mirrors = rules::delegate_macro::DelegateMacro::mirror_names(
                project,
                &primary,
                None,
                &migratable,
            )
            .join(", ");
            let real = rules::delegate_macro::DelegateMacro::real_idents(impl_block);
            if real.is_empty() {
                violations.push(RuleViolation::from_file(project.absolute_src_path(rel_path), rules::delegate_macro::DelegateMacro::CODE, format!(
                        "inherent impl for `{primary}` is not annotated with `#[atomic_delegates]` — add it, empty each body and move it to {mirrors} (one `pub fn` + `test_usage` per file)"
                    )));
            } else {
                let kept = real
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ");
                violations.push(RuleViolation::from_file(project.absolute_src_path(rel_path), rules::delegate_macro::DelegateMacro::CODE, format!(
                        "inherent impl for `{primary}` mixes shells with hand-written methods — split it into a plain block keeping {kept} and an `#[atomic_delegates]` block with empty bodies moved to {mirrors} (one `pub fn` + `test_usage` per file)"
                    )));
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use std::path::PathBuf;

    use super::rule_check;
    use crate::rules::delegate_macro::DelegateMacro;
    use crate::Project;

    #[test]
    fn test_usage() {
        let new_ident: syn::Ident = syn::parse_str("new").unwrap();
        let other: syn::Ident = syn::parse_str("increment").unwrap();
        assert!(rules::delegate_macro::DelegateMacro::is_reserved(
            &new_ident
        ));
        assert!(!rules::delegate_macro::DelegateMacro::is_reserved(&other));

        let real: syn::ItemImpl = syn::parse_quote! {
            impl Foo { pub const fn new() -> Self { Self } }
        };
        assert!(rules::delegate_macro::DelegateMacro::all_methods_are_real_reserved(&real));

        let delegated: syn::ItemImpl = syn::parse_quote! {
            impl Foo { pub fn new() -> Self { crate::methods::foo::new() } }
        };
        assert!(!rules::delegate_macro::DelegateMacro::all_methods_are_real_reserved(&delegated));

        let mixed: syn::ItemImpl = syn::parse_quote! {
            impl Foo { pub fn new() -> Self { Self } pub fn other(&self) {} }
        };
        assert!(!rules::delegate_macro::DelegateMacro::all_methods_are_real_reserved(&mixed));
    }

    #[test]
    fn test_usage_trait_shell_must_name_its_trait_when_stem_differs() {
        let bare = "pub struct Foo;\nimpl Rule for Foo {\n#[atomic_delegate(Foo)]\nfn check(&self, project: &Project) {}\n}\n";
        let mut project = Project::default();
        project
            .parsed_files
            .insert(PathBuf::from("foo.rs"), syn::parse_str(bare).unwrap());
        assert_eq!(rule_check(&DelegateMacro, &project).len(), 1);

        let named = bare.replace("#[atomic_delegate(Foo)]", "#[atomic_delegate(Foo, Rule)]");
        let mut clean = Project::default();
        clean
            .parsed_files
            .insert(PathBuf::from("foo.rs"), syn::parse_str(&named).unwrap());
        assert!(rule_check(&DelegateMacro, &clean).is_empty());
    }

    #[test]
    fn test_usage_flags_bare_trait_shell_but_exempts_real_body() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Rule for Foo { fn rule_check(&self, p: &Project) { crate::methods::foo::check(self, p) } }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0]
            .message
            .contains("__methods__/foo/rule_check.rs"));

        let mut real = Project::default();
        real.parsed_files.insert(
            PathBuf::from("bar.rs"),
            syn::parse_str(
                "pub struct Bar;\nimpl Visitor for Bar { fn visit(&self, x: u32) { let y = x + 1; visit_child(y) } }\n",
            )
            .unwrap(),
        );
        assert!(rule_check(&DelegateMacro, &real).is_empty());
    }

    #[test]
    fn test_usage_flags_duplicate_annotated_shell() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Rule for Foo { fn rule_check(&self) {} }\n#[atomic_delegates]\nimpl Rule for Foo { fn rule_check(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert!(violations.iter().any(|d| d.message.contains("duplicate")));
    }

    #[test]
    fn test_usage_two_from_impls_are_not_duplicates() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("temperature.rs"),
            syn::parse_str(
                "pub struct Temperature;\n#[atomic_delegates]\nimpl From<Celsius> for Temperature { fn from(c: Celsius) -> Self {} }\n#[atomic_delegates]\nimpl From<Kelvin> for Temperature { fn from(k: Kelvin) -> Self {} }\nimpl From<Rankine> for Temperature { #[atomic_delegate(Temperature)] fn from(r: Rankine) -> Self {} }\n",
            )
            .unwrap(),
        );
        let messages: Vec<String> = rule_check(&DelegateMacro, &project)
            .into_iter()
            .map(|v| v.message)
            .collect();
        assert!(!messages.iter().any(|m| m.contains("duplicate")));
        assert!(messages
            .iter()
            .any(|m| m.contains("__methods__/temperature/from_rankine.rs")));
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
        let violations = rule_check(&DelegateMacro, &project);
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
        let violations = rule_check(&DelegateMacro, &project);
        assert!(violations.iter().any(|d| d.message.contains(
            "holds constructor, `pub` fn shells in one block — split into one block per `impl_item_order` group"
        )));
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn stop(&self) {} pub(crate) fn step(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert!(violations.iter().any(|d| d.message.contains(
            "holds `pub` fn, `pub(crate)` fn shells in one block — split into one block per `impl_item_order` group"
        )));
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
        let violations = rule_check(&DelegateMacro, &project);
        assert!(
            violations
                .iter()
                .any(|d| d.message.contains("merge into one block")),
            "expected merge diagnostic, got {violations:?}"
        );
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
        assert!(!rule_check(&DelegateMacro, &project)
            .iter()
            .any(|d| d.message.contains("merge into one block")));
    }

    #[test]
    fn test_usage_fn_shell_in_bare_trait_block_is_clean() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Rule for Foo { fn name(&self) -> &'static str { Self::NAME } #[atomic_delegate(Foo)] fn rule_check(&self) {} }\n",
            )
            .unwrap(),
        );
        assert!(rule_check(&DelegateMacro, &project).is_empty());
    }

    #[test]
    fn test_usage_fn_shell_reserved_new_is_flagged() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Foo { #[atomic_delegate(Foo)] pub fn new() -> Self {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert!(violations.iter().any(|d| d.message.contains("constructor")));
    }

    #[test]
    fn test_usage_cfg_test_impl_is_skipped() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[cfg(test)]\nimpl Foo { fn help(&self) { foo_help::help(self) } }\n",
            )
            .unwrap(),
        );
        assert!(rule_check(&DelegateMacro, &project).is_empty());
    }

    #[test]
    fn test_usage_redundant_fn_attr_in_annotated_block() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { #[atomic_delegate(Foo)] pub fn run(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert!(violations.iter().any(|d| d.message.contains("redundant")));
    }

    #[test]
    fn test_usage_inherent_mixed_demands_split() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Foo { fn run(&self) { crate::methods::foo::run(self) } fn compute(&self) -> i32 { let x = 1; x + 1 } }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("split"));
        assert!(violations[0].message.contains("__methods__/foo/run.rs"));
    }

    #[test]
    fn test_usage_all_fn_shell_inherent_is_clean() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Foo { #[atomic_delegate(Foo)] pub fn run(&self) {} }\n",
            )
            .unwrap(),
        );
        assert!(rule_check(&DelegateMacro, &project).is_empty());
    }

    #[test]
    fn test_usage_bare_trait_methods_dispatch_is_flagged() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Rule for Foo { fn rule_check(&self) { crate::methods::foo::check(self) } }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0]
            .message
            .contains("__methods__/foo/rule_check.rs"));
    }

    #[test]
    fn test_usage_bare_trait_message_suggests_fn_attr() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Rule for Foo { fn rule_check(&self, p: &Project) { crate::methods::foo::check(self, p) } }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("#[atomic_delegate("));
    }

    #[test]
    fn test_usage_plain_path_call_body_is_not_a_delegate() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("resubscribe_gate.rs"),
            syn::parse_str(
                "pub struct ResubscribeGate;\n#[rustfmt::skip]\nimpl ResubscribeGate {\n    pub fn answered(&mut self) -> u32 { std::mem::take(&mut self.unanswered) }\n}\n",
            )
            .unwrap(),
        );
        assert!(rule_check(&DelegateMacro, &project).is_empty());
    }

    #[test]
    fn test_usage_module_call_with_receiver_in_plain_impl_is_flagged() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("player.rs"),
            syn::parse_str(
                "pub struct Player;\n#[rustfmt::skip]\nimpl Player {\n    pub fn heal(&mut self, amount: u32) { crate::methods::player::heal(self, amount) }\n}\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert_eq!(violations.len(), 1, "{violations:?}");
        assert!(violations[0].message.contains("__methods__/player/heal.rs"));

        let mut builder = Project::default();
        builder.parsed_files.insert(
            PathBuf::from("arg_id.rs"),
            syn::parse_str(
                "pub struct ArgId;\n#[rustfmt::skip]\nimpl ArgId { pub fn has_priority(self) -> Condition { rules::has_priority(self) } }\n",
            )
            .unwrap(),
        );
        let builder_violations = rule_check(&DelegateMacro, &builder);
        assert!(
            builder_violations.is_empty(),
            "a domain builder call was read as a delegate shell: {builder_violations:?}"
        );
    }

    #[test]
    fn test_usage_message_names_mirror_files() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\nimpl Foo { pub fn run(&self) {} pub fn stop(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = rule_check(&DelegateMacro, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("__methods__/foo/run.rs"));
        assert!(violations[0].message.contains("__methods__/foo/stop.rs"));
    }
}

// no test_usage necessary
