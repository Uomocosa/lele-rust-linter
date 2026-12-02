use crate::rules;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(
    _self: &rules::domain_import::DomainImport,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();

    for source in project.content_sources() {
        let rel_path = source.relative_path;
        let file = source.file;
        for item in &file.items {
            if let syn::Item::Use(item_use) = item {
                if let Some(msg) = rules::domain_import::DomainImport::check_import(
                    item_use,
                    &project.dunder_paths,
                ) {
                    if rules::domain_import::DomainImport::is_exempt_glob(
                        item_use, project, rel_path,
                    ) {
                        continue;
                    }
                    violations.push(RuleViolation::from_site(
                        project.absolute_path(source.origin, rel_path),
                        rules::domain_import::DomainImport::find_use_line(item_use),
                        0,
                        rules::domain_import::DomainImport::CODE,
                        msg,
                    ));
                }
            }
        }
    }

    violations
}

#[cfg(test)]
mod tests {
    use crate::DunderPath;
    use std::path::PathBuf;

    use super::rule_check;
    use crate::rules;
    use crate::rules::domain_import::DomainImport;
    use crate::Entry;
    use crate::EntryKind;
    use crate::GlobImportEntry;
    use crate::Location;
    use crate::Project;

    #[test]
    fn test_usage() {
        let rule = rules::domain_import::DomainImport;
        let project = Project::default();
        assert!(rule_check(&rule, &project).is_empty());
    }
    use syn::parse_quote;

    #[test]
    fn test_usage_flags_direct_type_import() {
        let u: syn::ItemUse = parse_quote! { use crate::player::PlayerId; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_some()
        );
    }

    #[test]
    fn test_usage_allows_domain_import() {
        let u: syn::ItemUse = parse_quote! { use crate::player; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_none()
        );
    }

    #[test]
    fn test_usage_flags_subfolder_import() {
        let u: syn::ItemUse = parse_quote! { use crate::clicker::plugin::ClickerPlugin; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_some()
        );
    }

    #[test]
    fn test_usage_allows_super_import() {
        let u: syn::ItemUse = parse_quote! { use super::player_new; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_none()
        );
    }

    #[test]
    fn test_usage_exempts_pub_use() {
        let u: syn::ItemUse = parse_quote! { pub use player::Player; };
        assert!(rules::domain_import::DomainImport::is_pub_use(&u));
        let pub_crate: syn::ItemUse = parse_quote! { #[cfg(test)] pub(crate) use crate::legality::assert_datalog::translate_restrictions; };
        assert!(rules::domain_import::DomainImport::is_pub_use(&pub_crate));
        assert!(rules::domain_import::DomainImport::check_import(
            &pub_crate,
            &DunderPath::defaults()
        )
        .is_none());
    }

    #[test]
    fn test_usage_allows_cfg_test_pub_crate_reexports() {
        let dir = tempfile::tempdir().unwrap();
        let source = "#[cfg(test)]\npub(crate) use crate::legality::assert_datalog::assert_datalog;\n#[cfg(test)]\npub(crate) use crate::legality::assert_datalog::translate_restrictions;\n#[cfg(test)]\npub(crate) use crate::legality::relations::*;\n";
        let mut project = Project {
            src_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("prelude.rs"),
            absolute_path: dir.path().join("prelude.rs"),
            kind: EntryKind::File,
        });
        project
            .parsed_files
            .insert(PathBuf::from("prelude.rs"), syn::parse_str(source).unwrap());
        assert!(rule_check(&DomainImport, &project).is_empty());
    }

    #[test]
    fn test_usage_allows_direct_stutter_import() {
        let u: syn::ItemUse = parse_quote! { use crate::diagnostic::Diagnostic; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_none()
        );
    }

    #[test]
    fn test_usage_allows_trait_mount_item_imports() {
        let u: syn::ItemUse = parse_quote! { use crate::stock::traits::Greetable; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_none()
        );
    }

    #[test]
    fn test_usage_allows_cross_crate_trait_mount_imports() {
        let u: syn::ItemUse = parse_quote! { use other_crate::greeting::traits::Greetable; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_none()
        );
    }

    #[test]
    fn test_usage_flat_basic_reexports_are_pub_use_exempt() {
        let u: syn::ItemUse = parse_quote! { pub use basic::enums::HelloKind; };
        assert!(rules::domain_import::DomainImport::is_pub_use(&u));
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_none()
        );
    }

    #[test]
    fn test_usage_still_flags_direct_non_stutter_import() {
        let u: syn::ItemUse = parse_quote! { use crate::module_info::ModuleInfoMap; };
        assert!(
            rules::domain_import::DomainImport::check_import(&u, &DunderPath::defaults()).is_some()
        );
    }

    #[test]
    fn test_usage_reports_offending_line() {
        let dir = tempfile::tempdir().unwrap();
        let source = "use crate::player;\nuse crate::player::PlayerId;\n";
        let absolute_path = dir.path().join("probe.rs");
        std::fs::write(&absolute_path, source).unwrap();
        let mut project = Project {
            src_dir: dir.path().to_path_buf(),
            ..Project::default()
        };
        project.entries.push(Entry {
            relative_path: PathBuf::from("probe.rs"),
            absolute_path,
            kind: EntryKind::File,
        });
        project
            .parsed_files
            .insert(PathBuf::from("probe.rs"), syn::parse_str(source).unwrap());
        let violations = rule_check(&DomainImport, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].location, Location::Site { line: 2, col: 0 });
    }

    #[test]
    fn test_usage_allows_configured_prelude_glob_in_listed_folder() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            glob_imports: vec![GlobImportEntry {
                module: "testing::prelude".to_string(),
                folders: vec![PathBuf::from("src/cards")],
                reason: "Card fixtures read like oracle text.".to_string(),
            }],
            ..Project::default()
        };
        let source = "use crate::testing::prelude::*;\n";
        project.entries.push(Entry {
            relative_path: PathBuf::from("cards/a.rs"),
            absolute_path: dir.path().join("src/cards/a.rs"),
            kind: EntryKind::File,
        });
        project
            .parsed_files
            .insert(PathBuf::from("cards/a.rs"), syn::parse_str(source).unwrap());
        assert!(rule_check(&DomainImport, &project).is_empty());
    }

    #[test]
    fn test_usage_flags_configured_glob_outside_listed_folder() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            glob_imports: vec![GlobImportEntry {
                module: "testing::prelude".to_string(),
                folders: vec![PathBuf::from("src/cards")],
                reason: "Card fixtures read like oracle text.".to_string(),
            }],
            ..Project::default()
        };
        let source = "use crate::testing::prelude::*;\n";
        project.entries.push(Entry {
            relative_path: PathBuf::from("other/b.rs"),
            absolute_path: dir.path().join("src/other/b.rs"),
            kind: EntryKind::File,
        });
        project
            .parsed_files
            .insert(PathBuf::from("other/b.rs"), syn::parse_str(source).unwrap());
        let violations = rule_check(&DomainImport, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("glob import"));
    }

    #[test]
    fn test_usage_flags_other_glob_inside_listed_folder() {
        let dir = tempfile::tempdir().unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            glob_imports: vec![GlobImportEntry {
                module: "testing::prelude".to_string(),
                folders: vec![PathBuf::from("src/cards")],
                reason: "Card fixtures read like oracle text.".to_string(),
            }],
            ..Project::default()
        };
        let source = "use crate::other::*;\n";
        project.entries.push(Entry {
            relative_path: PathBuf::from("cards/c.rs"),
            absolute_path: dir.path().join("src/cards/c.rs"),
            kind: EntryKind::File,
        });
        project
            .parsed_files
            .insert(PathBuf::from("cards/c.rs"), syn::parse_str(source).unwrap());
        let violations = rule_check(&DomainImport, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("glob import"));
    }
}

// no test_usage necessary
