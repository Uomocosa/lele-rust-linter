use crate::common;
use crate::rules;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(
    _self: &rules::no_cross_domain_reexport::NoCrossDomainReexport,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();

    for (mod_rs_path, info) in &project.module_info {
        if common::SourcePath(mod_rs_path).is_crate_root() {
            continue;
        }
        let module_file = project
            .entries
            .iter()
            .find(|e| e.relative_path == *mod_rs_path)
            .map(|e| e.absolute_path.clone())
            .unwrap_or_else(|| project.root.join("src").join(mod_rs_path));
        if rules::no_cross_domain_reexport::NoCrossDomainReexport::is_listed_prelude(
            project,
            mod_rs_path,
        ) {
            let has_non_reexport = project.parsed_files.get(mod_rs_path).is_some_and(|file| {
                file.items.iter().any(|item| {
                    !matches!(item, syn::Item::Use(item_use)
                        if matches!(item_use.vis, syn::Visibility::Public(_)))
                })
            });
            if has_non_reexport {
                violations.push(RuleViolation::from_file(
                    module_file,
                    rules::no_cross_domain_reexport::NoCrossDomainReexport::CODE,
                    String::from(
                        "a prelude holds only `pub use` lines — move the other item out of this `mod.rs`",
                    ),
                ));
            }
            continue;
        }
        let own_domain =
            rules::no_cross_domain_reexport::NoCrossDomainReexport::own_domain_of(mod_rs_path);

        for reexport in &info.reexports {
            if let Some(target_domain) =
                rules::no_cross_domain_reexport::NoCrossDomainReexport::reexport_target_domain(
                    &reexport.segments,
                )
            {
                if target_domain != own_domain && !target_domain.is_empty() {
                    let reexported_path = reexport.segments.join("::");

                    violations.push(RuleViolation::from_file(
                        module_file.clone(),
                        rules::no_cross_domain_reexport::NoCrossDomainReexport::CODE,
                        format!(
                            "cross-domain re-export `pub use {}` in mod.rs — move it to lib.rs",
                            reexported_path
                        ),
                    ));
                }
            }
        }
    }

    violations
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::ModuleInfo;
    use crate::PreludeEntry;
    use crate::Project;
    use crate::Reexport;
    use std::path::Path;
    use std::path::PathBuf;

    use super::rule_check;

    #[test]
    fn test_usage() {
        let mut project = Project::default();
        project.module_info.insert(
            PathBuf::from("player/mod.rs"),
            ModuleInfo {
                rel_path: PathBuf::from("player/mod.rs"),
                declarations: Vec::new(),
                reexports: vec![Reexport {
                    segments: vec!["crate".into(), "stock".into(), "Item".into()],
                    is_glob: false,
                }],
            },
        );
        let violations = rule_check(
            &rules::no_cross_domain_reexport::NoCrossDomainReexport,
            &project,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("cross-domain re-export"));
    }

    #[test]
    fn test_usage_listed_prelude_allows_cross_domain_reexport() {
        let mut project = Project {
            preludes: vec![PreludeEntry {
                path: PathBuf::from("src/prelude"),
                reason: String::from("Card DSL names in one place."),
            }],
            ..Project::default()
        };
        project.module_info.insert(
            PathBuf::from("prelude/mod.rs"),
            ModuleInfo {
                rel_path: PathBuf::from("prelude/mod.rs"),
                declarations: Vec::new(),
                reexports: vec![Reexport {
                    segments: vec!["crate".into(), "stock".into(), "Item".into()],
                    is_glob: false,
                }],
            },
        );
        project.parsed_files.insert(
            PathBuf::from("prelude/mod.rs"),
            syn::parse_str("pub use crate::stock::Item;\n").unwrap(),
        );
        let violations = rule_check(
            &rules::no_cross_domain_reexport::NoCrossDomainReexport,
            &project,
        );
        assert!(violations.is_empty());
    }

    #[test]
    fn test_usage_unlisted_prelude_path_is_flagged() {
        let mut project = Project::default();
        project.module_info.insert(
            PathBuf::from("prelude/mod.rs"),
            ModuleInfo {
                rel_path: PathBuf::from("prelude/mod.rs"),
                declarations: Vec::new(),
                reexports: vec![Reexport {
                    segments: vec!["crate".into(), "stock".into(), "Item".into()],
                    is_glob: false,
                }],
            },
        );
        let violations = rule_check(
            &rules::no_cross_domain_reexport::NoCrossDomainReexport,
            &project,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("cross-domain re-export"));
    }

    #[test]
    fn test_usage_listed_prelude_with_fn_is_flagged() {
        let mut project = Project {
            preludes: vec![PreludeEntry {
                path: PathBuf::from("src/prelude"),
                reason: String::from("Card DSL names in one place."),
            }],
            ..Project::default()
        };
        project.module_info.insert(
            PathBuf::from("prelude/mod.rs"),
            ModuleInfo {
                rel_path: PathBuf::from("prelude/mod.rs"),
                declarations: Vec::new(),
                reexports: vec![Reexport {
                    segments: vec!["crate".into(), "stock".into(), "Item".into()],
                    is_glob: false,
                }],
            },
        );
        project.parsed_files.insert(
            PathBuf::from("prelude/mod.rs"),
            syn::parse_str("pub use crate::stock::Item;\npub fn helper() {}\n").unwrap(),
        );
        let violations = rule_check(
            &rules::no_cross_domain_reexport::NoCrossDomainReexport,
            &project,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("a prelude holds only"));
    }

    #[test]
    fn test_usage_grouped_cross_domain_reexport_is_flagged() {
        let mut project = Project::default();
        let (_, reexports) = ModuleInfo::parse_mod_rs("pub use crate::stock::{Item, Other};\n");
        assert_eq!(reexports.len(), 2);
        project.module_info.insert(
            PathBuf::from("player/mod.rs"),
            ModuleInfo {
                rel_path: PathBuf::from("player/mod.rs"),
                declarations: Vec::new(),
                reexports,
            },
        );
        let violations = rule_check(
            &rules::no_cross_domain_reexport::NoCrossDomainReexport,
            &project,
        );
        assert_eq!(violations.len(), 2);
        assert!(violations[0].message.contains("cross-domain re-export"));
    }

    #[test]
    fn test_usage_grouped_prelude_reexport_is_allowed() {
        let mut project = Project {
            preludes: vec![PreludeEntry {
                path: PathBuf::from("src/prelude"),
                reason: String::from("Card DSL names in one place."),
            }],
            ..Project::default()
        };
        let (_, reexports) = ModuleInfo::parse_mod_rs("pub use crate::stock::{Item, Other};\n");
        project.module_info.insert(
            PathBuf::from("prelude/mod.rs"),
            ModuleInfo {
                rel_path: PathBuf::from("prelude/mod.rs"),
                declarations: Vec::new(),
                reexports,
            },
        );
        project.parsed_files.insert(
            PathBuf::from("prelude/mod.rs"),
            syn::parse_str("pub use crate::stock::{Item, Other};\n").unwrap(),
        );
        let violations = rule_check(
            &rules::no_cross_domain_reexport::NoCrossDomainReexport,
            &project,
        );
        assert!(violations.is_empty());
    }

    #[test]
    fn reexport_target_domain_reads_crate_segment() {
        assert_eq!(
            rules::no_cross_domain_reexport::NoCrossDomainReexport::reexport_target_domain(&[
                "crate".into(),
                "bad_positional".into(),
                "Positional".into()
            ]),
            Some("bad_positional".into())
        );
        assert_eq!(
            rules::no_cross_domain_reexport::NoCrossDomainReexport::reexport_target_domain(&[
                "config".into(),
                "Config".into()
            ]),
            None
        );
        assert_eq!(
            rules::no_cross_domain_reexport::NoCrossDomainReexport::reexport_target_domain(&[]),
            None
        );
        assert_eq!(
            rules::no_cross_domain_reexport::NoCrossDomainReexport::reexport_target_domain(&[
                "event".into(),
                "PlayerEvent".into()
            ]),
            None
        );
    }

    #[test]
    fn test_usage_own_domain_uses_top_level_segment() {
        assert_eq!(
            rules::no_cross_domain_reexport::NoCrossDomainReexport::own_domain_of(Path::new(
                "discovery/room_peers/mod.rs"
            )),
            "discovery"
        );
        assert_eq!(
            rules::no_cross_domain_reexport::NoCrossDomainReexport::own_domain_of(Path::new(
                "player/mod.rs"
            )),
            "player"
        );
    }

    #[test]
    fn test_usage_flat_basic_reexports_are_own_domain() {
        assert_eq!(
            rules::no_cross_domain_reexport::NoCrossDomainReexport::reexport_target_domain(&[
                "basic".into(),
                "enums".into(),
                "HelloKind".into()
            ]),
            None
        );
    }
}
