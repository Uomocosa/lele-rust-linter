use crate::Config;
use crate::Error;
use crate::Project;
use crate::TestUsageMode;

pub fn apply_rule_knobs(project: &mut Project, config: &Config) -> Result<(), Error> {
    let Some(config) = config.as_ref() else {
        return Ok(());
    };
    Config::validate_rule_knobs(config)?;
    let Some(tables) = config.rules.get("lint") else {
        return Ok(());
    };
    if let Some(table) = tables.get("test_usage") {
        if table.mode.is_some() {
            project.test_usage_mode = Some(TestUsageMode::BranchingOnly);
        }
        project.test_usage_folders.clone_from(&table.folders);
    }
    if let Some(table) = tables.get("no_tests") {
        project.no_tests_folders.clone_from(&table.folders);
    }
    if let Some(table) = tables.get("docs") {
        project.docs_folders.clone_from(&table.folders);
    }
    if let Some(table) = tables.get("companion_colocation") {
        project
            .companion_colocation_folders
            .clone_from(&table.folders);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::apply_rule_knobs;
    use crate::Config;
    use crate::CrateLintConfig;
    use crate::Project;
    use crate::TestUsageMode;

    #[test]
    fn test_usage() {
        let config: CrateLintConfig = toml::from_str(
            "[rules.lint.test_usage]\nmode = \"branching-only\"\nfolders = [\"src/logic\"]\n\
             [rules.lint.no_tests]\nfolders = [\"src/terms\"]\n\
             [rules.lint.docs]\nfolders = [\"src/logic\"]\n\
             [rules.lint.companion_colocation]\nfolders = [\"src/terms\"]\n",
        )
        .unwrap();
        let mut project = Project::default();
        apply_rule_knobs(&mut project, &Config(Some(config))).unwrap();
        assert_eq!(project.test_usage_mode, Some(TestUsageMode::BranchingOnly));
        assert_eq!(
            project.test_usage_folders,
            vec![std::path::PathBuf::from("src/logic")]
        );
        assert_eq!(
            project.no_tests_folders,
            vec![std::path::PathBuf::from("src/terms")]
        );
        assert_eq!(
            project.docs_folders,
            vec![std::path::PathBuf::from("src/logic")]
        );
        assert_eq!(
            project.companion_colocation_folders,
            vec![std::path::PathBuf::from("src/terms")]
        );
    }

    #[test]
    fn test_usage_absent_tables_leave_defaults() {
        let mut project = Project::default();
        apply_rule_knobs(&mut project, &Config::default()).unwrap();
        assert_eq!(project.test_usage_mode, None);
        assert!(
            project.test_usage_folders.is_empty(),
            "{}",
            project.test_usage_folders.len()
        );
        assert!(
            project.no_tests_folders.is_empty(),
            "{}",
            project.no_tests_folders.len()
        );
        assert!(
            project.docs_folders.is_empty(),
            "{}",
            project.docs_folders.len()
        );
        assert!(
            project.companion_colocation_folders.is_empty(),
            "{}",
            project.companion_colocation_folders.len()
        );
    }

    #[test]
    fn test_usage_bad_knob_is_rejected() {
        let config: CrateLintConfig =
            toml::from_str("[rules.lint.no_comments]\nmode = \"branching-only\"\n").unwrap();
        let mut project = Project::default();
        assert!(apply_rule_knobs(&mut project, &Config(Some(config))).is_err());
    }
}
