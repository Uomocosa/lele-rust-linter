use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use crate::config;
use crate::Config;
use crate::Error;
use crate::Linter;
use crate::WorkspaceConfig;

pub fn resolve_for_crate(
    workspace: &WorkspaceConfig,
    crate_dir: &Path,
) -> Result<(Config, PathBuf), Error> {
    let config_path = crate_dir.join(config::CONFIG_FILENAME);
    if !config_path.is_file() {
        return Err(Error::MissingCrateConfig(config_path));
    }
    let crate_file = Config::try_from_crate_path(&config_path)?;
    let names = Linter::default()
        .rules
        .iter()
        .map(|rule| format!("{}.{}", rule.namespace(), rule.name()))
        .collect::<BTreeSet<_>>();
    let section = Config::merge_rules(workspace, &crate_file, &names)?;
    let config_dir = crate_dir.canonicalize().map_err(Error::Io)?;
    Ok((Config(Some(section)), config_dir))
}

#[cfg(test)]
mod tests {
    use super::resolve_for_crate;
    use crate::Config;
    use crate::Error;
    use crate::Linter;
    use crate::Project;
    use crate::RuleLevel;
    use crate::RuleViolation;
    use crate::WorkspaceConfig;

    #[test]
    fn test_usage() {
        let root = tempfile::tempdir().unwrap();
        let crate_dir = root.path().join("crates").join("demo");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let workspace_path = root.path().join("lele.toml");
        std::fs::write(
            &workspace_path,
            "[workspace]\n\
             members = [\"crates/demo\"]\n\
             [workspace.rules.lint.test_usage]\n\
             level = \"deny\"\n\
             reason = \"workspace baseline\"\n",
        )
        .unwrap();
        std::fs::write(
            crate_dir.join("lele.toml"),
            "[rules.lint.test_usage]\nworkspace = true\n",
        )
        .unwrap();
        let workspace = WorkspaceConfig::try_from_path(&workspace_path).unwrap();
        let (config, config_dir) = resolve_for_crate(&workspace, &crate_dir).unwrap();
        assert_eq!(config_dir, crate_dir.canonicalize().unwrap());
        let table = &config.as_ref().unwrap().rules["lint"]["test_usage"];
        assert_eq!(table.level, Some(RuleLevel::Deny));
        assert!(!Config::is_synthesized_off(table));
    }

    #[test]
    fn missing_crate_file_is_a_hard_error() {
        let root = tempfile::tempdir().unwrap();
        let crate_dir = root.path().join("crates").join("demo");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let workspace_path = root.path().join("lele.toml");
        std::fs::write(
            &workspace_path,
            "[workspace]\nmembers = [\"crates/demo\"]\n",
        )
        .unwrap();
        let workspace = WorkspaceConfig::try_from_path(&workspace_path).unwrap();
        let error = resolve_for_crate(&workspace, &crate_dir).unwrap_err();
        assert!(matches!(error, Error::MissingCrateConfig(_)));
        assert!(error.to_string().contains("lele.toml"));
    }

    #[test]
    fn exemption_root_is_relative_to_the_crate() {
        let root = tempfile::tempdir().unwrap();
        let crate_dir = root.path().join("crates").join("demo");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let workspace_path = root.path().join("lele.toml");
        std::fs::write(
            &workspace_path,
            "[workspace]\nmembers = [\"crates/demo\"]\n",
        )
        .unwrap();
        std::fs::write(
            crate_dir.join("lele.toml"),
            "[rules.lint.test_usage]\nlevel = \"deny\"\n\
             [[rules.lint.test_usage.exempt]]\n\
             path = \"src/generated\"\nreason = \"generated code\"\n",
        )
        .unwrap();
        let workspace = WorkspaceConfig::try_from_path(&workspace_path).unwrap();
        let (config, config_dir) = resolve_for_crate(&workspace, &crate_dir).unwrap();
        let project = Project {
            root: crate_dir.clone(),
            config_dir,
            ..Project::default()
        };
        let mut linter = Linter::default();
        linter.apply_rule_settings(&config).unwrap();
        let code = linter
            .rules
            .iter()
            .find(|rule| rule.name() == "test_usage")
            .map(|rule| rule.code())
            .unwrap();
        let exemption = linter
            .exemptions
            .iter()
            .find(|entry| entry.code == code)
            .unwrap();
        let inside = RuleViolation::from_file(
            crate_dir.join("src").join("generated").join("x.rs"),
            code,
            String::from("probe"),
        );
        let outside = RuleViolation::from_file(
            crate_dir.join("src").join("handwritten.rs"),
            code,
            String::from("probe"),
        );
        assert!(exemption.matches(&inside, &project));
        assert!(!exemption.matches(&outside, &project));
    }
}
