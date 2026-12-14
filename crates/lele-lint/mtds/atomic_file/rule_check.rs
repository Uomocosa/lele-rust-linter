use crate::common;
use crate::rules;
use crate::CompanionGraph;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(_self: &rules::atomic_file::AtomicFile, project: &Project) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    let known_stems = rules::atomic_file::AtomicFile::known_type_stems(project);
    let declared = project.collect_declared();
    let companion_graph = if project.companion_colocation_folders.is_empty() {
        None
    } else {
        Some(CompanionGraph::from(project))
    };

    for (rel_path, file) in &project.parsed_files {
        if project.is_exempt_source_path(rel_path) {
            continue;
        }
        violations.extend(rules::atomic_file::AtomicFile::check_delegate_shape(
            rel_path,
            file,
            project,
            &known_stems,
            &declared,
        ));
        let companions = companion_graph.as_ref().and_then(|graph| {
            if !project.is_in_rule_folders(&project.companion_colocation_folders, rel_path) {
                return None;
            }
            let stem = rel_path.file_stem().and_then(|stem| stem.to_str())?;
            let primary = common::SourceFile(file).primary_type_name(stem)?;
            Some(graph.companions_of(&primary))
        });
        violations.extend(rules::atomic_file::AtomicFile::check_atomic_file(
            file,
            rel_path,
            project,
            &known_stems,
            companions.as_ref(),
        ));
    }

    violations
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::DunderPath;
    use crate::Identifier;
    use std::collections::HashSet;

    use super::rule_check;
    use crate::rules::atomic_file::AtomicFile;
    use crate::testing;
    use crate::Project;
    use std::path::{Path, PathBuf};

    #[test]
    fn collect_pub_items_names_exposed_items() {
        let file: syn::File =
            syn::parse_str("pub struct AtomicFile;\npub fn helper() {}\nfn private() {}").unwrap();
        let items = rules::atomic_file::AtomicFile::collect_pub_items(&file);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "AtomicFile");
        assert_eq!(items[1].name, "helper");

        let with_macro: syn::File = syn::parse_str(
            "macro_rules! assert_datalog { () => {} }\npub(crate) use assert_datalog;\npub fn bind_event_arguments() {}\npub fn translate_restrictions() {}\n",
        )
        .unwrap();
        let macro_items = rules::atomic_file::AtomicFile::collect_pub_items(&with_macro);
        assert_eq!(macro_items.len(), 3, "exported macro was not counted");
        assert_eq!(macro_items[0].name, "assert_datalog");

        let project = Project {
            dunder_paths: DunderPath::defaults(),
            ..Project::default()
        };
        assert!(project.is_exempt_source_path(Path::new("rules/mod.rs")));
        assert!(!project.is_exempt_source_path(Path::new("rules/atomic_file.rs")));
    }

    #[test]
    fn test_usage_suffix_exemption_needs_known_parent() {
        let project = Project {
            root: std::path::PathBuf::from("."),
            src_dir: std::path::PathBuf::from("src"),
            entries: Vec::new(),
            module_info: std::collections::HashMap::default(),
            parsed_files: std::collections::HashMap::default(),
            ..Project::default()
        };
        let known: HashSet<String> = HashSet::from(["lele_config".to_string()]);
        let empty: HashSet<String> = HashSet::new();

        let violations = rules::atomic_file::AtomicFile::check_filename_match(
            "load",
            "lele_config_load",
            Path::new("lele_config_load.rs"),
            &project,
            &known,
        );
        assert!(violations.is_empty());

        let violations = rules::atomic_file::AtomicFile::check_filename_match(
            "load",
            "config_load",
            Path::new("config_load.rs"),
            &project,
            &empty,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("filename mismatch"));

        assert!(Identifier("freenet_client_connect")
            .longest_type_prefix(&known)
            .is_none());
        let with_prefix: HashSet<String> = HashSet::from(["freenet_client".to_string()]);
        assert_eq!(
            Identifier("freenet_client_connect").longest_type_prefix(&with_prefix),
            Some("freenet_client")
        );
    }

    #[test]
    fn test_usage_fn_file_purity_flags_exposed_type() {
        let project = Project {
            root: std::path::PathBuf::from("."),
            src_dir: std::path::PathBuf::from("src"),
            entries: Vec::new(),
            module_info: std::collections::HashMap::default(),
            parsed_files: std::collections::HashMap::default(),
            ..Project::default()
        };
        let file: syn::File =
            syn::parse_str("pub struct Cache { pub x: u32 }\npub fn discover() {}\n").unwrap();
        let violations = rules::atomic_file::AtomicFile::check_fn_file_purity(
            &file,
            "discover",
            Path::new("discover.rs"),
            &project,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("must hold only its fn"));
    }

    #[test]
    fn test_usage_fn_file_purity_allows_private_struct() {
        let project = Project {
            root: std::path::PathBuf::from("."),
            src_dir: std::path::PathBuf::from("src"),
            entries: Vec::new(),
            module_info: std::collections::HashMap::default(),
            parsed_files: std::collections::HashMap::default(),
            ..Project::default()
        };
        let file: syn::File =
            syn::parse_str("struct Cache { x: u32 }\npub fn discover() {}\n").unwrap();
        let violations = rules::atomic_file::AtomicFile::check_fn_file_purity(
            &file,
            "discover",
            Path::new("discover.rs"),
            &project,
        );
        assert!(violations.is_empty());
    }

    #[test]
    fn test_usage_fn_file_purity_flags_pub_const() {
        let project = Project {
            root: std::path::PathBuf::from("."),
            src_dir: std::path::PathBuf::from("src"),
            entries: Vec::new(),
            module_info: std::collections::HashMap::default(),
            parsed_files: std::collections::HashMap::default(),
            ..Project::default()
        };
        let file: syn::File =
            syn::parse_str("pub const MAX: usize = 8;\npub fn discover() {}\n").unwrap();
        let violations = rules::atomic_file::AtomicFile::check_fn_file_purity(
            &file,
            "discover",
            Path::new("discover.rs"),
            &project,
        );
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("constants.rs"));
    }

    #[test]
    fn test_usage() {
        let project = testing::parsed_project(testing::relative_project(), &[
            (
                "project.rs",
                "pub struct Project;\n#[atomic_delegates]\nimpl Project { pub fn discover() {} }\n",
            ),
            (
                "project_parse_source_files.rs",
                "pub(crate) fn parse_source_files() {}\n",
            ),
        ]);
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            violations
                .iter()
                .any(|d| d.message.contains("rename it to `parse_source_files.rs`")),
            "expected rename diagnostic, got {violations:?}"
        );

        let macro_project = testing::parsed_project(testing::relative_project(), &[(
            "assert_datalog.rs",
            "pub fn bind_event_arguments() {}\nmacro_rules! assert_datalog { () => {} }\npub(crate) use assert_datalog;\npub fn translate_restrictions() {}\n",
        )]);
        let macro_violations = rule_check(&AtomicFile, &macro_project);
        assert!(
            !macro_violations
                .iter()
                .any(|d| d.message.contains("filename mismatch")),
            "a file named after its exported macro was flagged: {macro_violations:?}"
        );
        assert!(
            macro_violations
                .iter()
                .any(|d| d.message.contains("only one public item per file")),
            "the other public items were not reported: {macro_violations:?}"
        );

        let companion_project = testing::parsed_project(testing::relative_project(), &[(
            "game_id.rs",
            "#[macro_export]\nmacro_rules! game_id { () => {} }\npub struct GameId(pub String);\n",
        )]);
        let companion_violations = rule_check(&AtomicFile, &companion_project);
        assert!(
            !companion_violations
                .iter()
                .any(|d| d.message.contains("only one public item per file")),
            "a same-named macro companion was reported: {companion_violations:?}"
        );
    }

    #[test]
    fn test_usage_flags_mislocated_delegate_file() {
        let project = testing::parsed_project(testing::relative_project(), &[
            (
                "project.rs",
                "pub struct Project;\n#[atomic_delegates]\nimpl Project { pub fn discover() {} }\n",
            ),
            ("project_discover.rs", "pub fn discover() {}\n"),
        ]);
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            violations
                .iter()
                .any(|d| d.message.contains("move it to `mtds/project/discover.rs`")),
            "expected mislocated diagnostic, got {violations:?}"
        );
    }

    #[test]
    fn test_usage_type_file_with_underscore_stem_is_clean() {
        let project = testing::parsed_project(
            testing::relative_project(),
            &[("player_id.rs", "pub struct PlayerId(pub u64);\n")],
        );
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            !violations
                .iter()
                .any(|d| d.message.contains("looks like a method file")),
            "unexpected method-file diagnostic, got {violations:?}"
        );

        let alias_project = testing::parsed_project(
            testing::relative_project(),
            &[
                ("held.rs", "pub enum Held { A }\n"),
                ("held_topics.rs", "pub type HeldTopics = Vec<u8>;\n"),
            ],
        );
        let alias_violations = rule_check(&AtomicFile, &alias_project);
        assert!(
            !alias_violations.iter().any(|d| {
                d.message.contains("looks like a method file") && d.message.contains("held_topics")
            }),
            "alias file flagged as method file, got {alias_violations:?}"
        );
    }

    #[test]
    fn test_usage_bevy_systems_file_passes() {
        let mut base = testing::relative_project();
        base.dunder_paths = DunderPath::defaults();
        let project = testing::parsed_project(
            base,
            &[
                ("direct_dial/libp2p_events.rs", "pub struct Libp2pEvents;\n"),
                (
                    "direct_dial/__bevy_systems__/libp2p_events_to_dial_inputs.rs",
                    "pub fn libp2p_events_to_dial_inputs() {}\n",
                ),
            ],
        );
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            violations.is_empty(),
            "expected no violations for __bevy_systems__ file, got {violations:?}"
        );
    }

    #[test]
    fn test_usage_bevy_systems_file_stays_fully_checked() {
        let project = Project {
            dunder_paths: DunderPath::defaults(),
            root: PathBuf::from("."),
            src_dir: PathBuf::from("src"),
            parsed_files: std::collections::HashMap::from([(
                PathBuf::from("direct_dial/__bevy_systems__/poll_input.rs"),
                syn::parse_str("pub fn poll_input() {}\npub fn poll_input_more() {}\n").unwrap(),
            )]),
            ..Project::default()
        };
        let violations = rule_check(&AtomicFile, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0]
            .message
            .contains("only one public item per file"));
    }

    #[test]
    fn test_usage_non_bevy_systems_lookalike_still_flagged() {
        let project = testing::parsed_project(
            testing::relative_project(),
            &[
                ("direct_dial/libp2p_events.rs", "pub struct Libp2pEvents;\n"),
                (
                    "direct_dial/libp2p_events_to_dial_inputs.rs",
                    "pub fn libp2p_events_to_dial_inputs() {}\n",
                ),
            ],
        );
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            violations
                .iter()
                .any(|d| d.message.contains("looks like a method file")),
            "expected method-file diagnostic, got {violations:?}"
        );
    }

    #[test]
    fn test_usage_companions_stay_under_active_folders() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![PathBuf::from("src/terms")],
                ..testing::relative_project()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host { helper: Helper }\npub struct Helper(pub u8);\n",
                ),
                ("terms/mod.rs", "pub mod host;\n"),
            ],
        );
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            !violations
                .iter()
                .any(|d| d.message.contains("only one public item per file")),
            "companions stay, got {violations:?}"
        );
    }

    #[test]
    fn test_usage_colocation_still_fires_without_folders() {
        let project = testing::parsed_project(
            testing::relative_project(),
            &[(
                "terms/host.rs",
                "pub struct Host { helper: Helper }\npub struct Helper(pub u8);\n",
            )],
        );
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            violations
                .iter()
                .any(|d| d.message.contains("move `pub struct Helper`")),
            "expected atomic diagnostic, got {violations:?}"
        );
    }

    #[test]
    fn test_usage_shared_extra_still_fires_under_active_folders() {
        let project = testing::parsed_project(
            Project {
                companion_colocation_folders: vec![PathBuf::from("src/terms")],
                ..testing::relative_project()
            },
            &[
                (
                    "terms/host.rs",
                    "pub struct Host { helper: Helper }\npub struct Helper(pub u8);\n",
                ),
                ("terms/other.rs", "pub struct Other { helper: Helper }\n"),
            ],
        );
        let violations = rule_check(&AtomicFile, &project);
        assert!(
            violations
                .iter()
                .any(|d| d.message.contains("move `pub struct Helper`")),
            "expected atomic diagnostic, got {violations:?}"
        );
    }
}
