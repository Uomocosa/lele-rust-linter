use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::common;
use crate::rules;
use crate::CompanionGraph;
use crate::MemberUseCache;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(
    _self: &rules::companion_colocation::CompanionColocation,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    if project.companion_colocation_folders.is_empty() {
        return violations;
    }
    let mut graph = CompanionGraph::from(project);
    MemberUseCache::process_wide().add_foreign_users(&mut graph, &project.root);
    let mut file_of: BTreeMap<String, PathBuf> = BTreeMap::new();
    let mut primary_of: BTreeMap<PathBuf, String> = BTreeMap::new();
    for (rel_path, file) in &project.parsed_files {
        if !project.is_in_rule_folders(&project.companion_colocation_folders, rel_path) {
            continue;
        }
        let Some(stem) = rel_path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        if let Some(name) = common::SourceFile(file).primary_type_name(stem) {
            file_of.insert(name.clone(), rel_path.clone());
            primary_of.insert(rel_path.clone(), name);
        }
    }
    for (rel_path, name) in &primary_of {
        let Some(file) = project.parsed_files.get(rel_path) else {
            continue;
        };
        if rules::atomic_file::AtomicFile::collect_pub_items(file).len() != 1 {
            continue;
        }
        let Some(host) = graph.sole_user(name) else {
            continue;
        };
        let Some(host_rel) = file_of.get(&host) else {
            continue;
        };
        if rel_path.parent() != host_rel.parent() {
            continue;
        }
        let host_file_name = host_rel
            .file_name()
            .and_then(|stem| stem.to_str())
            .unwrap_or("");
        violations.push(RuleViolation::from_file(
            project.absolute_src_path(rel_path),
            rules::companion_colocation::CompanionColocation::CODE,
            format!("move `{name}` into `{host_file_name}` — `{name}` is only used by `{host}`"),
        ));
    }
    for (rel_path, host) in &primary_of {
        let Some(file) = project.parsed_files.get(rel_path) else {
            continue;
        };
        let extras: Vec<(String, bool)> = rules::atomic_file::AtomicFile::collect_pub_items(file)
            .into_iter()
            .filter(|item| item.name != *host)
            .map(|item| {
                let is_public = file.items.iter().any(|node| match node {
                    syn::Item::Struct(struct_item) => {
                        struct_item.ident == item.name
                            && matches!(struct_item.vis, syn::Visibility::Public(_))
                    }
                    syn::Item::Enum(enum_item) => {
                        enum_item.ident == item.name
                            && matches!(enum_item.vis, syn::Visibility::Public(_))
                    }
                    syn::Item::Fn(fn_item) => {
                        fn_item.sig.ident == item.name
                            && matches!(fn_item.vis, syn::Visibility::Public(_))
                    }
                    _ => false,
                });
                (item.name, is_public)
            })
            .collect();
        if extras.is_empty() {
            continue;
        }
        let host_file_name = rel_path
            .file_name()
            .and_then(|stem| stem.to_str())
            .unwrap_or("");
        let companions = graph.companions_of(host);
        for (extra, _) in &extras {
            if companions.contains(extra) {
                continue;
            }
            violations.push(RuleViolation::from_file(
                project.absolute_src_path(rel_path),
                rules::companion_colocation::CompanionColocation::CODE,
                format!(
                    "split `{extra}` out of `{host_file_name}` — `{extra}` is not a companion of `{host}`"
                ),
            ));
        }
        let present: Vec<String> = extras
            .iter()
            .filter(|(extra, _)| companions.contains(extra))
            .map(|(extra, _)| extra.clone())
            .collect();
        let expected =
            rules::companion_colocation::CompanionColocation::expected_order(file, host, &present);
        if present.len() > 1 && present != expected {
            let order = expected
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ");
            violations.push(RuleViolation::from_file(
                project.absolute_src_path(rel_path),
                rules::companion_colocation::CompanionColocation::CODE,
                format!(
                    "companions in `{host_file_name}` are out of order — list companions of `{host}` in field-mention order, then method-signature order: {order}"
                ),
            ));
        }
        let public_companions: Vec<String> = extras
            .iter()
            .filter(|(extra, is_public)| *is_public && companions.contains(extra))
            .map(|(extra, _)| extra.clone())
            .collect();
        if !public_companions.is_empty() {
            let folder_mod_rel = rel_path
                .parent()
                .unwrap_or(std::path::Path::new(""))
                .join("mod.rs");
            let missing = match project.parsed_files.get(&folder_mod_rel) {
                Some(folder_mod) => {
                    rules::companion_colocation::CompanionColocation::missing_reexports(
                        folder_mod,
                        &public_companions,
                    )
                }
                None => public_companions.clone(),
            };
            for name in missing {
                violations.push(RuleViolation::from_file(
                    project.absolute_src_path(rel_path),
                    rules::companion_colocation::CompanionColocation::CODE,
                    format!(
                        "re-export public companion `{name}` from `{}`",
                        folder_mod_rel.display()
                    ),
                ));
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::rule_check;
    use crate::rules;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                ("terms/host.rs", "pub struct Host { orphan: Orphan }"),
                ("terms/orphan.rs", "pub struct Orphan(pub u8);"),
                ("terms/mod.rs", "pub mod host;\npub mod orphan;"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0]
            .message
            .contains("move `Orphan` into `host.rs`"));
    }

    #[test]
    fn test_usage_rule_off_without_folders() {
        let project = testing::parsed_project(
            Project::default(),
            &[
                ("terms/host.rs", "pub struct Host { orphan: Orphan }"),
                ("terms/orphan.rs", "pub struct Orphan(pub u8);"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_usage_primary_type_is_never_reported_as_an_extra() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                (
                    "terms/sacrifice.rs",
                    "pub struct SacrificeRequest(pub u8);\npub struct Sacrifice { request: SacrificeRequest }",
                ),
                ("terms/mod.rs", "pub mod sacrifice;"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        let messages: Vec<&str> = violations
            .iter()
            .map(|violation| violation.message.as_str())
            .collect();
        assert!(
            !messages
                .iter()
                .any(|message| message.contains("split `Sacrifice`")),
            "{messages:#?}"
        );
    }

    #[test]
    fn test_usage_second_user_keeps_standalone_file() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                ("terms/host.rs", "pub struct Host { shared: Shared }"),
                ("terms/other.rs", "pub struct Other { shared: Shared }"),
                ("terms/shared.rs", "pub struct Shared(pub u8);"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_usage_cross_folder_host_is_not_a_move_target() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![
                    std::path::PathBuf::from("src/terms"),
                    std::path::PathBuf::from("src/logic"),
                ],
                ..Project::default()
            },
            &[
                ("logic/host.rs", "pub struct Host { orphan: Orphan }"),
                ("terms/orphan.rs", "pub struct Orphan(pub u8);"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert!(violations.is_empty(), "{violations:#?}");
    }

    #[test]
    fn test_usage_host_outside_folders_is_silent() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                ("logic/host.rs", "pub struct Host { orphan: Orphan }"),
                ("terms/orphan.rs", "pub struct Orphan(pub u8);"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_usage_split_order_and_reexport_fire() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host { alpha: Alpha, beta: Beta, stray: Stray }\npub struct Beta(pub u8);\npub struct Alpha(pub u8);\npub struct Stray(pub u8);",
                ),
                ("terms/other.rs", "pub struct Other { stray: Stray }"),
                ("terms/mod.rs", "pub mod host;\npub mod other;"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        let messages: Vec<&str> = violations
            .iter()
            .map(|violation| violation.message.as_str())
            .collect();
        assert!(
            messages
                .iter()
                .any(|message| message.contains("split `Stray`")),
            "{messages:#?}"
        );
        assert!(
            messages
                .iter()
                .any(|message| message.contains("out of order")),
            "{messages:#?}"
        );
        assert!(
            messages
                .iter()
                .any(|message| message.contains("re-export public companion `Alpha`")),
            "{messages:#?}"
        );
        assert!(
            messages
                .iter()
                .any(|message| message.contains("re-export public companion `Beta`")),
            "{messages:#?}"
        );
    }

    #[test]
    fn test_usage_signature_only_companion_moves_into_host_file() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host;\nimpl Host { pub fn costs_more(&self) -> CostChange { todo!() } }",
                ),
                ("terms/cost_change.rs", "pub struct CostChange(pub u8);"),
                ("terms/mod.rs", "pub mod host;\npub mod cost_change;"),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert_eq!(violations.len(), 1, "{violations:#?}");
        assert!(violations[0]
            .message
            .contains("move `CostChange` into `host.rs`"));
    }

    #[test]
    fn test_usage_delegate_body_companion_in_host_file_is_clean() {
        let mut project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host;\npub struct CostChange(pub u8);\nimpl Host { pub fn costs_more(&self) -> CostChange {} }",
                ),
                ("terms/mod.rs", "pub mod host;\npub use host::CostChange;"),
            ],
        );
        project.methods_parsed_files.insert(
            std::path::PathBuf::from("host/costs_more.rs"),
            syn::parse_str("pub fn costs_more(host: &Host) -> CostChange { CostChange(1) }")
                .unwrap(),
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert!(violations.is_empty(), "{violations:#?}");
    }

    #[test]
    fn test_usage_inline_signature_companions_in_signature_order_are_clean() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host;\npub struct CostChange(pub u8);\npub struct CostChanges(pub u8);\npub struct OtherChange(pub u8);\nimpl Host { pub fn costs_more(&self) -> CostChange { CostChange(1) } pub fn costs_less(&self) -> OtherChange { OtherChange(2) } }\nimpl CostChange { pub fn to(&self) -> CostChanges { CostChanges(3) } }",
                ),
                (
                    "terms/mod.rs",
                    "pub mod host;\npub use host::{CostChange, CostChanges, OtherChange};",
                ),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert!(violations.is_empty(), "{violations:#?}");
    }

    #[test]
    fn test_usage_inline_signature_companions_out_of_order_name_signature_order() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host;\npub struct OtherChange(pub u8);\npub struct CostChanges(pub u8);\npub struct CostChange(pub u8);\nimpl Host { pub fn costs_more(&self) -> CostChange { CostChange(1) } pub fn costs_less(&self) -> OtherChange { OtherChange(2) } }\nimpl CostChange { pub fn to(&self) -> CostChanges { CostChanges(3) } }",
                ),
                (
                    "terms/mod.rs",
                    "pub mod host;\npub use host::{CostChange, CostChanges, OtherChange};",
                ),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert_eq!(violations.len(), 1, "{violations:#?}");
        assert!(
            violations[0].message.contains("out of order"),
            "{violations:#?}"
        );
        assert!(
            violations[0]
                .message
                .contains("`CostChange`, `CostChanges`, `OtherChange`"),
            "{violations:#?}"
        );
    }

    #[test]
    fn test_usage_free_fn_outside_methods_folder_disqualifies_move() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                ("terms/host.rs", "pub struct Host { shared: Shared }"),
                ("terms/shared.rs", "pub struct Shared(pub u8);"),
                ("terms/helper.rs", "pub fn helper() -> Shared { todo!() }"),
                (
                    "terms/mod.rs",
                    "pub mod host;\npub mod shared;\npub mod helper;",
                ),
            ],
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert!(violations.is_empty(), "{violations:#?}");
    }

    #[test]
    fn test_usage_delegate_body_whose_first_param_is_not_the_host_is_split() {
        let mut project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host;\npub struct CostChange(pub u8);\nimpl Host { pub fn costs_more(&self) -> CostChange {} }",
                ),
                ("terms/mod.rs", "pub mod host;\npub use host::CostChange;"),
            ],
        );
        project.methods_parsed_files.insert(
            std::path::PathBuf::from("host/costs_more.rs"),
            syn::parse_str("pub fn costs_more(level: u8) -> CostChange { CostChange(level) }")
                .unwrap(),
        );
        let violations = rule_check(&rules::companion_colocation::CompanionColocation, &project);
        assert_eq!(violations.len(), 1, "{violations:#?}");
        assert!(violations[0]
            .message
            .contains("split `CostChange` out of `host.rs`"));
    }
}
