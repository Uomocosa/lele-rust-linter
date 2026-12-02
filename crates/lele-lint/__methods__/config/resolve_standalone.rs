use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use crate::Config;
use crate::CrateToml;
use crate::Error;
use crate::LeleToml;
use crate::Linter;
use crate::RuleLevel;
use crate::RuleTable;
use crate::WorkspaceSection;

const CRATE_KEYS: [&str; 10] = [
    "package",
    "rules",
    "boundary",
    "flat_dir",
    "glob_import",
    "prelude",
    "entry_points",
    "inline_trait_methods",
    "e2e_test_dirs",
    "layout",
];

pub fn resolve_standalone(
    linter: &Linter,
    path: &Path,
    fallback: &Path,
) -> Result<(Config, PathBuf), Error> {
    let content = std::fs::read_to_string(path).map_err(Error::Io)?;
    let value: toml::Value = toml::from_str(&content)?;
    let table = value.as_table();
    let has_lele = table.is_some_and(|table| table.contains_key("lele"));
    let has_crate =
        table.is_some_and(|table| CRATE_KEYS.iter().any(|key| table.contains_key(*key)));
    if has_lele && has_crate {
        return Err(Error::MixedConfigShape);
    }
    let dir = path
        .canonicalize()
        .map_err(Error::Io)?
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| fallback.to_path_buf());
    let names = linter
        .rules
        .iter()
        .map(|rule| format!("{}.{}", rule.namespace(), rule.name()))
        .collect::<BTreeSet<_>>();
    if !has_crate {
        let parsed: LeleToml = toml::from_str(&content)?;
        let mut section = parsed.lele;
        for qualified in &names {
            let Some((namespace, name)) = qualified.split_once('.') else {
                continue;
            };
            let namespace_rules = section.rules.entry(namespace.to_owned()).or_default();
            if !namespace_rules.contains_key(name) {
                namespace_rules.insert(
                    name.to_owned(),
                    RuleTable {
                        level: Some(RuleLevel::Off),
                        synthesized_off: true,
                        ..RuleTable::default()
                    },
                );
            }
        }
        return Ok((Config(Some(section)), dir));
    }
    let crate_file: CrateToml = toml::from_str(&content)?;
    let section = Config::merge_rules(&WorkspaceSection::default(), &crate_file, &names)?;
    Ok((Config(Some(section)), dir))
}

#[cfg(test)]
mod tests {
    use crate::Config;
    use crate::Error;
    use crate::Linter;
    use crate::RuleLevel;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[package]\ninherit_all = true\n").unwrap();
        let linter = Linter::default();
        let (config, config_dir) = Config::resolve_standalone(&linter, &path, dir.path()).unwrap();
        assert_eq!(config_dir, dir.path().canonicalize().unwrap());
        let section = config.as_ref().unwrap();
        assert_eq!(
            section.rules["lint"]["test_usage"].level,
            Some(RuleLevel::Deny)
        );
        assert!(!Config::is_synthesized_off(
            &section.rules["lint"]["test_usage"]
        ));
    }

    #[test]
    fn legacy_config_without_rule_tables_turns_all_rules_off() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[lele.project]\n").unwrap();
        let linter = Linter::default();
        let (config, _) = Config::resolve_standalone(&linter, &path, dir.path()).unwrap();
        let mut linter = Linter::default();
        let relaxed = linter.apply_rule_settings(&config).unwrap();
        assert!(
            relaxed.iter().all(|entry| entry.is_unlisted()),
            "absent rules are reported as unlisted, never as relaxations"
        );
        assert_eq!(linter.rules.len(), 0, "no rule table means no rule runs");
    }

    #[test]
    fn standalone_inherit_all_off_synthesizes_off() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[package]\ninherit_all = false\n").unwrap();
        let linter = Linter::default();
        let (config, _) = Config::resolve_standalone(&linter, &path, dir.path()).unwrap();
        let table = &config.as_ref().unwrap().rules["lint"]["test_usage"];
        assert_eq!(table.level, Some(RuleLevel::Off));
        assert!(Config::is_synthesized_off(table));
    }

    #[test]
    fn standalone_keeps_listed_rules_and_facts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[package]\ninherit_all = false\n\
             [rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"local baseline\"\n\
             [[rules.lint.test_usage.exempt]]\npath = \"src/generated\"\nreason = \"generated\"\n\
             [[flat_dir]]\npath = \"src/rules\"\nreason = \"one file per rule\"\n",
        )
        .unwrap();
        let linter = Linter::default();
        let (config, _) = Config::resolve_standalone(&linter, &path, dir.path()).unwrap();
        let section = config.as_ref().unwrap();
        let table = &section.rules["lint"]["test_usage"];
        assert_eq!(table.level, Some(RuleLevel::Deny));
        assert_eq!(table.exempt.len(), 1);
        assert_eq!(section.project.flat_dir.len(), 1);
        assert!(Config::is_synthesized_off(
            &section.rules["lint"]["no_comments"]
        ));
    }

    #[test]
    fn standalone_workspace_true_errors_without_workspace() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[rules.lint.test_usage]\nworkspace = true\n").unwrap();
        let linter = Linter::default();
        let error = Config::resolve_standalone(&linter, &path, dir.path()).unwrap_err();
        assert!(matches!(error, Error::MissingWorkspaceRule { .. }));
        assert!(error.to_string().contains("no workspace"), "{error}");
    }

    #[test]
    fn standalone_mixed_lele_and_crate_keys_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[lele.project]\n[package]\ninherit_all = true\n").unwrap();
        let linter = Linter::default();
        let error = Config::resolve_standalone(&linter, &path, dir.path()).unwrap_err();
        assert!(matches!(error, Error::MixedConfigShape));
    }

    #[test]
    fn standalone_legacy_file_loads_as_before() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[lele.project]\ne2e_test_dirs = [\"tests\"]\n").unwrap();
        let linter = Linter::default();
        let (config, config_dir) = Config::resolve_standalone(&linter, &path, dir.path()).unwrap();
        assert_eq!(config_dir, dir.path().canonicalize().unwrap());
        let section = config.as_ref().unwrap();
        assert_eq!(section.project.e2e_test_dirs.len(), 1);
        assert!(
            section
                .rules
                .values()
                .flat_map(|tables| tables.values())
                .all(Config::is_synthesized_off),
            "legacy config keeps its project facts and synthesizes every rule off"
        );
    }
}
