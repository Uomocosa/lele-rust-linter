use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::Config;
use crate::ConfigSync;
use crate::CrateLintConfig;
use crate::CrateToml;
use crate::Error;
use crate::ProjectSection;
use crate::RuleAlias;
use crate::RuleLevel;
use crate::RuleTable;
use crate::WorkspaceSection;

pub fn merge_rules_with_aliases(
    workspace: &WorkspaceSection,
    crate_file: &CrateToml,
    names: &BTreeSet<String>,
    aliases: &[RuleAlias],
) -> Result<CrateLintConfig, Error> {
    let namespaces = names
        .iter()
        .filter_map(|qualified| qualified.split_once('.').map(|(namespace, _)| namespace))
        .collect::<BTreeSet<_>>();

    let mut alias_notes: Vec<String> = Vec::new();
    let mut noted: BTreeSet<(String, String)> = BTreeSet::new();

    let mut workspace_grouped: BTreeMap<String, BTreeMap<String, Vec<RuleTable>>> = BTreeMap::new();
    for (namespace, tables) in &workspace.rules {
        for (name, table) in tables {
            let alias = aliases
                .iter()
                .find(|alias| alias.namespace == namespace && alias.old == name);
            let effective_name = match alias {
                Some(alias) => {
                    if noted.insert((namespace.clone(), name.clone())) {
                        alias_notes.push(ConfigSync::alias_note(alias));
                    }
                    let Some(new_name) = alias.new else {
                        continue;
                    };
                    new_name
                }
                None => name.as_str(),
            };
            if !table.exempt.is_empty() {
                return Err(Error::WorkspaceRuleExempt {
                    rule: format!("{namespace}.{effective_name}"),
                });
            }
            workspace_grouped
                .entry(namespace.clone())
                .or_default()
                .entry(effective_name.to_owned())
                .or_default()
                .push(RuleTable {
                    level: table.level,
                    reason: table.reason.clone(),
                    exempt: table.exempt.clone(),
                    workspace: table.workspace,
                    mode: table.mode.clone(),
                    folders: table.folders.clone(),
                    synthesized_off: table.synthesized_off,
                });
        }
    }
    let mut workspace_rules: BTreeMap<String, BTreeMap<String, RuleTable>> = BTreeMap::new();
    for (namespace, tables) in workspace_grouped {
        let mut combined = BTreeMap::new();
        for (name, grouped) in tables {
            combined.insert(name, Config::combine_aliased_rule_tables(&grouped));
        }
        workspace_rules.insert(namespace, combined);
    }

    let mut crate_grouped: BTreeMap<String, BTreeMap<String, Vec<RuleTable>>> = BTreeMap::new();
    for (namespace, tables) in &crate_file.rules {
        if !namespaces.contains(namespace.as_str()) {
            continue;
        }
        for (name, table) in tables {
            let alias = aliases
                .iter()
                .find(|alias| alias.namespace == namespace && alias.old == name);
            let effective_name = match alias {
                Some(alias) => {
                    if noted.insert((namespace.clone(), name.clone())) {
                        alias_notes.push(ConfigSync::alias_note(alias));
                    }
                    let Some(new_name) = alias.new else {
                        continue;
                    };
                    new_name
                }
                None => name.as_str(),
            };
            let individual = if table.workspace == Some(true) {
                let base = workspace_rules
                    .get(namespace)
                    .and_then(|tables| tables.get(effective_name))
                    .ok_or_else(|| Error::MissingWorkspaceRule {
                        rule: format!("{namespace}.{effective_name}"),
                    })?;
                let mut merged = RuleTable {
                    level: base.level,
                    reason: base.reason.clone(),
                    exempt: Vec::new(),
                    workspace: None,
                    mode: base.mode.clone(),
                    folders: base.folders.clone(),
                    synthesized_off: false,
                };
                if table.level.is_some() {
                    merged.level = table.level;
                }
                if table.reason.is_some() {
                    merged.reason.clone_from(&table.reason);
                }
                if !table.exempt.is_empty() {
                    merged.exempt.clone_from(&table.exempt);
                }
                if table.mode.is_some() {
                    merged.mode.clone_from(&table.mode);
                }
                if !table.folders.is_empty() {
                    merged.folders.clone_from(&table.folders);
                }
                merged
            } else {
                RuleTable {
                    level: table.level,
                    reason: table.reason.clone(),
                    exempt: table.exempt.clone(),
                    workspace: None,
                    mode: table.mode.clone(),
                    folders: table.folders.clone(),
                    synthesized_off: table.synthesized_off,
                }
            };
            crate_grouped
                .entry(namespace.clone())
                .or_default()
                .entry(effective_name.to_owned())
                .or_default()
                .push(individual);
        }
    }
    let mut rules: BTreeMap<String, BTreeMap<String, RuleTable>> = BTreeMap::new();
    for (namespace, tables) in crate_grouped {
        let mut combined = BTreeMap::new();
        for (name, grouped) in tables {
            combined.insert(name, Config::combine_aliased_rule_tables(&grouped));
        }
        rules.insert(namespace, combined);
    }

    for qualified in names {
        let Some((namespace, name)) = qualified.split_once('.') else {
            continue;
        };
        let namespace_rules = rules.entry(namespace.to_owned()).or_default();
        if namespace_rules.contains_key(name) {
            continue;
        }
        let table = RuleTable {
            level: Some(RuleLevel::Off),
            synthesized_off: true,
            ..RuleTable::default()
        };
        namespace_rules.insert(name.to_owned(), table);
    }

    let project = ProjectSection {
        boundary: crate_file.boundary.clone(),
        flat_dir: crate_file.flat_dir.clone(),
        glob_import: crate_file.glob_import.clone(),
        prelude: crate_file.prelude.clone(),
        entry_points: crate_file.entry_points.clone(),
        inline_trait_methods: crate_file.inline_trait_methods.clone(),
        e2e_test_dirs: crate_file.e2e_test_dirs.clone(),
        layout: crate_file.layout.clone(),
        ..ProjectSection::default()
    };
    Ok(CrateLintConfig {
        project,
        rules,
        alias_notes,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::merge_rules_with_aliases;
    use crate::Config;
    use crate::CrateToml;
    use crate::Error;
    use crate::RuleAlias;
    use crate::RuleLevel;
    use crate::WorkspaceSection;
    use crate::RULE_ALIASES;

    #[test]
    fn test_usage() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml =
            toml::from_str("[rules.lint.test_usage]\nworkspace = true\n").unwrap();
        let config = merge_rules_with_aliases(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap();
        let table = &config.rules["lint"]["test_usage"];
        assert_eq!(table.level, Some(RuleLevel::Deny));
        assert_eq!(table.reason.as_deref(), Some("workspace baseline"));
        assert!(!Config::is_synthesized_off(table));
    }

    #[test]
    fn workspace_true_takes_local_level_override() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml = toml::from_str(
            "[rules.lint.test_usage]\nworkspace = true\nlevel = \"off\"\nreason = \"local choice\"\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap();
        let table = &config.rules["lint"]["test_usage"];
        assert_eq!(table.level, Some(RuleLevel::Off));
        assert_eq!(table.reason.as_deref(), Some("local choice"));
    }

    #[test]
    fn local_rule_takes_workspace_exempt() {
        let workspace: WorkspaceSection = WorkspaceSection::default();
        let crate_file: CrateToml = toml::from_str(
            "[rules.lint.test_usage]\nlevel = \"off\"\nreason = \"local choice\"\n\
             [[rules.lint.test_usage.exempt]]\npath = \"src/generated\"\nreason = \"generated\"\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap();
        let table = &config.rules["lint"]["test_usage"];
        assert_eq!(table.level, Some(RuleLevel::Off));
        assert_eq!(table.exempt.len(), 1);
    }

    #[test]
    fn unlisted_rule_is_synthesized_off_without_reason() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml = CrateToml::default();
        let config = merge_rules_with_aliases(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap();
        let table = &config.rules["lint"]["no_comments"];
        assert_eq!(table.level, Some(RuleLevel::Off));
        assert!(Config::is_synthesized_off(table));
        assert!(table.reason.is_none());
        assert_eq!(table.exempt.len(), 0);
    }

    #[test]
    fn workspace_true_without_workspace_rule_errors() {
        let crate_file: CrateToml =
            toml::from_str("[rules.lint.test_usage]\nworkspace = true\n").unwrap();
        let error = merge_rules_with_aliases(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap_err();
        assert!(matches!(error, Error::MissingWorkspaceRule { .. }));
    }

    #[test]
    fn workspace_exempt_uses_dedicated_variant() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.lint.test_usage]\nlevel = \"deny\"\n\
             [[rules.lint.test_usage.exempt]]\npath = \"src/x\"\nreason = \"legacy\"\n",
        )
        .unwrap();
        let error = merge_rules_with_aliases(
            &workspace,
            &CrateToml::default(),
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap_err();
        assert!(matches!(error, Error::WorkspaceRuleExempt { .. }));
    }

    #[test]
    fn foreign_namespace_is_ignored() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.verdigris.rule_doc_text]\nlevel = \"deny\"\n\
             [rules.bevy.bevy_ui]\nlevel = \"deny\"\n",
        )
        .unwrap();
        let crate_file: CrateToml = toml::from_str(
            "[rules.verdigris.rule_doc_text]\nworkspace = true\n\
             [rules.bevy.bevy_ui]\nlevel = \"off\"\nreason = \"no ui\"\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap();
        assert!(!config.rules.contains_key("verdigris"));
        assert!(!config.rules.contains_key("bevy"));
        assert!(!config.rules.contains_key("lint.test_usage"));
    }

    #[test]
    fn bevy_namespaced_rule_merges_when_in_names() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.bevy.bevy_ui]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml =
            toml::from_str("[rules.bevy.bevy_ui]\nworkspace = true\n").unwrap();
        let config = merge_rules_with_aliases(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("bevy.bevy_ui"),
            ]),
            RULE_ALIASES,
        )
        .unwrap();
        let table = &config.rules["bevy"]["bevy_ui"];
        assert_eq!(table.level, Some(RuleLevel::Deny));
        assert_eq!(table.reason.as_deref(), Some("workspace baseline"));
        assert!(!Config::is_synthesized_off(table));
    }

    #[test]
    fn crate_facts_are_copied_into_the_section() {
        let crate_file: CrateToml = toml::from_str(
            "[[boundary]]\nname = \"headless\"\nwhy = \"pure\"\nfolders = [\"src\"]\n\
             [[flat_dir]]\npath = \"src/rules\"\nreason = \"one file per rule\"\n\
             [layout]\nroots = [\"src\"]\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
            RULE_ALIASES,
        )
        .unwrap();
        assert_eq!(config.project.boundary.len(), 1);
        assert_eq!(config.project.flat_dir.len(), 1);
        assert_eq!(config.project.layout.roots.len(), 1);
    }

    #[test]
    fn old_name_renames_to_the_new_rule() {
        let aliases = [RuleAlias {
            namespace: "lint",
            old: "old_rule",
            new: Some("target_rule"),
            removed_code: None,
        }];
        let crate_file: CrateToml = toml::from_str(
            "[rules.lint.old_rule]\nlevel = \"deny\"\n\
             [[rules.lint.old_rule.exempt]]\npath = \"src/legacy\"\nreason = \"mirror\"\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([String::from("lint.target_rule")]),
            &aliases,
        )
        .unwrap();
        let table = &config.rules["lint"]["target_rule"];
        assert_eq!(table.level, Some(RuleLevel::Deny));
        assert_eq!(table.exempt.len(), 1);
        assert!(!config.rules["lint"].contains_key("old_rule"));
        assert_eq!(
            config.alias_notes,
            vec![String::from(
                "renamed: old_rule -> target_rule (old name accepted until the next release)"
            )]
        );
    }

    #[test]
    fn two_old_names_merge_into_one_new_rule() {
        let aliases = [
            RuleAlias {
                namespace: "lint",
                old: "first_old_rule",
                new: Some("target_rule"),
                removed_code: None,
            },
            RuleAlias {
                namespace: "lint",
                old: "second_old_rule",
                new: Some("target_rule"),
                removed_code: None,
            },
        ];
        let crate_file: CrateToml = toml::from_str(
            "[rules.lint.first_old_rule]\nlevel = \"off\"\nreason = \"first off\"\n\
             [[rules.lint.first_old_rule.exempt]]\npath = \"src/first\"\nreason = \"first mirror\"\n\
             [rules.lint.second_old_rule]\nlevel = \"deny\"\n\
             [[rules.lint.second_old_rule.exempt]]\npath = \"src/second\"\nreason = \"second mirror\"\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([String::from("lint.target_rule")]),
            &aliases,
        )
        .unwrap();
        let table = &config.rules["lint"]["target_rule"];
        assert_eq!(table.level, Some(RuleLevel::Deny));
        assert_eq!(table.exempt.len(), 2);
        assert_eq!(config.alias_notes.len(), 2);
    }

    #[test]
    fn merged_old_names_are_off_only_when_every_table_is_off() {
        let aliases = [
            RuleAlias {
                namespace: "lint",
                old: "first_old_rule",
                new: Some("target_rule"),
                removed_code: None,
            },
            RuleAlias {
                namespace: "lint",
                old: "second_old_rule",
                new: Some("target_rule"),
                removed_code: None,
            },
        ];
        let crate_file: CrateToml = toml::from_str(
            "[rules.lint.first_old_rule]\nlevel = \"off\"\nreason = \"first off\"\n\
             [rules.lint.second_old_rule]\nlevel = \"off\"\nreason = \"second off\"\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([String::from("lint.target_rule")]),
            &aliases,
        )
        .unwrap();
        let table = &config.rules["lint"]["target_rule"];
        assert_eq!(table.level, Some(RuleLevel::Off));
        assert_eq!(table.reason.as_deref(), Some("first off"));
    }

    #[test]
    fn workspace_old_name_feeds_a_workspace_true_new_table() {
        let aliases = [RuleAlias {
            namespace: "lint",
            old: "old_rule",
            new: Some("target_rule"),
            removed_code: None,
        }];
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.lint.old_rule]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml =
            toml::from_str("[rules.lint.old_rule]\nworkspace = true\n").unwrap();
        let config = merge_rules_with_aliases(
            &workspace,
            &crate_file,
            &BTreeSet::from([String::from("lint.target_rule")]),
            &aliases,
        )
        .unwrap();
        let table = &config.rules["lint"]["target_rule"];
        assert_eq!(table.level, Some(RuleLevel::Deny));
        assert_eq!(table.reason.as_deref(), Some("workspace baseline"));
        assert_eq!(config.alias_notes.len(), 1);
    }

    #[test]
    fn removed_old_name_is_ignored_with_a_note() {
        let crate_file: CrateToml = toml::from_str(
            "[rules.lint.method_file_co_location]\nworkspace = true\nlevel = \"deny\"\n",
        )
        .unwrap();
        let config = merge_rules_with_aliases(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([String::from("lint.test_usage")]),
            RULE_ALIASES,
        )
        .unwrap();
        assert!(!config
            .rules
            .get("lint")
            .is_some_and(|tables| tables.contains_key("method_file_co_location")));
        assert_eq!(
            config.alias_notes,
            vec![String::from(
                "removed: method_file_co_location (LELECORE003) — delete this table"
            )]
        );
    }
}
