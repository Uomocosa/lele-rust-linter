use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::CrateToml;
use crate::Error;
use crate::LeleSection;
use crate::ProjectSection;
use crate::RuleLevel;
use crate::RuleTable;
use crate::WorkspaceSection;

pub fn merge_rules(
    workspace: &WorkspaceSection,
    crate_file: &CrateToml,
    names: &BTreeSet<String>,
) -> Result<LeleSection, Error> {
    let namespaces = names
        .iter()
        .filter_map(|qualified| qualified.split_once('.').map(|(namespace, _)| namespace))
        .collect::<BTreeSet<_>>();

    let mut rules: BTreeMap<String, BTreeMap<String, RuleTable>> = BTreeMap::new();

    for (namespace, tables) in &workspace.rules {
        for (name, table) in tables {
            if !table.exempt.is_empty() {
                return Err(Error::WorkspaceRuleExempt {
                    rule: format!("{namespace}.{name}"),
                });
            }
            if !namespaces.contains(namespace.as_str()) || !crate_file.package.inherit_all {
                continue;
            }
            let merged = RuleTable {
                level: table.level,
                reason: table.reason.clone(),
                exempt: Vec::new(),
                workspace: None,
                mode: table.mode.clone(),
                folders: table.folders.clone(),
                synthesized_off: false,
            };
            rules
                .entry(namespace.clone())
                .or_default()
                .insert(name.clone(), merged);
        }
    }

    for (namespace, tables) in &crate_file.rules {
        if !namespaces.contains(namespace.as_str()) {
            continue;
        }
        for (name, table) in tables {
            let merged = if table.workspace == Some(true) {
                let base = workspace
                    .rules
                    .get(namespace)
                    .and_then(|tables| tables.get(name))
                    .ok_or_else(|| Error::MissingWorkspaceRule {
                        rule: format!("{namespace}.{name}"),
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
            rules
                .entry(namespace.clone())
                .or_default()
                .insert(name.clone(), merged);
        }
    }

    for qualified in names {
        let Some((namespace, name)) = qualified.split_once('.') else {
            continue;
        };
        let namespace_rules = rules.entry(namespace.to_owned()).or_default();
        if namespace_rules.contains_key(name) {
            continue;
        }
        let table = if crate_file.package.inherit_all {
            RuleTable {
                level: Some(RuleLevel::Deny),
                ..RuleTable::default()
            }
        } else {
            RuleTable {
                level: Some(RuleLevel::Off),
                synthesized_off: true,
                ..RuleTable::default()
            }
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
    Ok(LeleSection { project, rules })
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::merge_rules;
    use crate::Config;
    use crate::CrateToml;
    use crate::Error;
    use crate::RuleLevel;
    use crate::WorkspaceSection;

    #[test]
    fn test_usage() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml =
            toml::from_str("[rules.lint.test_usage]\nworkspace = true\n").unwrap();
        let section = merge_rules(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
        )
        .unwrap();
        let table = &section.rules["lint"]["test_usage"];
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
        let section = merge_rules(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
        )
        .unwrap();
        let table = &section.rules["lint"]["test_usage"];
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
        let section = merge_rules(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
        )
        .unwrap();
        let table = &section.rules["lint"]["test_usage"];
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
        let section = merge_rules(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
        )
        .unwrap();
        let table = &section.rules["lint"]["no_comments"];
        assert_eq!(table.level, Some(RuleLevel::Off));
        assert!(Config::is_synthesized_off(table));
        assert!(table.reason.is_none());
        assert_eq!(table.exempt.len(), 0);
    }

    #[test]
    fn inherit_all_makes_unlisted_rules_deny() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml = toml::from_str("[package]\ninherit_all = true\n").unwrap();
        let section = merge_rules(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
        )
        .unwrap();
        let inherited = &section.rules["lint"]["test_usage"];
        assert_eq!(inherited.level, Some(RuleLevel::Deny));
        assert!(!Config::is_synthesized_off(inherited));
        let unlisted = &section.rules["lint"]["no_comments"];
        assert_eq!(unlisted.level, Some(RuleLevel::Deny));
        assert!(!Config::is_synthesized_off(unlisted));
    }

    #[test]
    fn workspace_true_without_workspace_rule_errors() {
        let crate_file: CrateToml =
            toml::from_str("[rules.lint.test_usage]\nworkspace = true\n").unwrap();
        let error = merge_rules(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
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
        let error = merge_rules(
            &workspace,
            &CrateToml::default(),
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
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
        let section = merge_rules(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
        )
        .unwrap();
        assert!(!section.rules.contains_key("verdigris"));
        assert!(!section.rules.contains_key("bevy"));
        assert!(!section.rules.contains_key("lint.test_usage"));
    }

    #[test]
    fn bevy_namespaced_rule_merges_when_in_names() {
        let workspace: WorkspaceSection = toml::from_str(
            "[rules.bevy.bevy_ui]\nlevel = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        let crate_file: CrateToml =
            toml::from_str("[rules.bevy.bevy_ui]\nworkspace = true\n").unwrap();
        let section = merge_rules(
            &workspace,
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("bevy.bevy_ui"),
            ]),
        )
        .unwrap();
        let table = &section.rules["bevy"]["bevy_ui"];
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
        let section = merge_rules(
            &WorkspaceSection::default(),
            &crate_file,
            &BTreeSet::from([
                String::from("lint.test_usage"),
                String::from("lint.no_comments"),
            ]),
        )
        .unwrap();
        assert_eq!(section.project.boundary.len(), 1);
        assert_eq!(section.project.flat_dir.len(), 1);
        assert_eq!(section.project.layout.roots.len(), 1);
    }
}
