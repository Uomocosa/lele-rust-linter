use std::path::Path;

use crate::Error;
use crate::WorkspaceToml;

pub fn try_from_workspace_path(path: &Path) -> Result<WorkspaceToml, Error> {
    let content = std::fs::read_to_string(path).map_err(Error::Io)?;
    let value: toml::Value = toml::from_str(&content)?;
    if value
        .as_table()
        .is_some_and(|table| table.contains_key("lele"))
    {
        return Err(Error::LegacyConfigShape);
    }
    let parsed: WorkspaceToml = toml::from_str(&content)?;
    for (namespace, rules) in &parsed.workspace.rules {
        for (name, table) in rules {
            if !table.exempt.is_empty() {
                return Err(Error::WorkspaceRuleExempt {
                    rule: format!("{namespace}.{name}"),
                });
            }
        }
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::Config;
    use crate::Error;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\n\
             members = [\"crates/lele-lint\", \"crates/lele-bevy-lint\"]\n\
             exclude = [\"crates/lele-lint-test-crates\"]\n\
             \n\
             [workspace.rules.lint.no_allow_attributes]\n\
             level = \"deny\"\n\
             reason = \"baseline\"\n\
             \n\
             [workspace.honesty]\n\
             declared_dishonest = [\"legacy_scan\"]\n\
             \n\
             [[workspace.linter]]\n\
             name = \"verdigris\"\n\
             command = [\"cargo\", \"run\", \"-q\", \"-p\", \"verdigris-lint\", \"--\"]\n",
        )
        .unwrap();
        let parsed = Config::try_from_workspace_path(&path).unwrap();
        let workspace = parsed.workspace;
        assert_eq!(workspace.members.len(), 2);
        assert_eq!(
            workspace.exclude,
            vec![PathBuf::from("crates/lele-lint-test-crates")]
        );
        let rule = workspace
            .rules
            .get("lint")
            .and_then(|rules| rules.get("no_allow_attributes"))
            .unwrap();
        assert!(rule.level.is_some());
        assert_eq!(workspace.honesty.declared_dishonest, vec!["legacy_scan"]);
        assert_eq!(workspace.linter[0].name, "verdigris");
        assert_eq!(workspace.linter[0].command.len(), 6);
    }

    #[test]
    fn workspace_rule_defaults_to_no_workspace_flag() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\n\
             [workspace.rules.lint.no_comments]\n\
             level = \"deny\"\n",
        )
        .unwrap();
        let parsed = Config::try_from_workspace_path(&path).unwrap();
        let rule = parsed
            .workspace
            .rules
            .get("lint")
            .and_then(|rules| rules.get("no_comments"))
            .unwrap();
        assert_eq!(rule.workspace, None);
        assert!(!rule.synthesized_off);
    }

    #[test]
    fn workspace_rule_accepts_workspace_true() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\n\
             [workspace.rules.lint.no_comments]\n\
             workspace = true\n",
        )
        .unwrap();
        let parsed = Config::try_from_workspace_path(&path).unwrap();
        let rule = parsed
            .workspace
            .rules
            .get("lint")
            .and_then(|rules| rules.get("no_comments"))
            .unwrap();
        assert_eq!(rule.workspace, Some(true));
    }

    #[test]
    fn workspace_file_with_legacy_lele_table_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = []\n\n[lele.project]\n").unwrap();
        let error = Config::try_from_workspace_path(&path).unwrap_err();
        assert!(matches!(error, Error::LegacyConfigShape), "{error:?}");
    }

    #[test]
    fn rejects_unknown_workspace_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nunknown = 1\n").unwrap();
        let error = Config::try_from_workspace_path(&path).unwrap_err();
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("unknown"), "{source}");
    }

    #[test]
    fn rejects_unknown_workspace_rule_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\n\
             [workspace.rules.lint.no_comments]\n\
             level = \"deny\"\n\
             unknown = 1\n",
        )
        .unwrap();
        let error = Config::try_from_workspace_path(&path).unwrap_err();
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("unknown"), "{source}");
    }

    #[test]
    fn rejects_workspace_rule_exempt() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\n\
             [workspace.rules.lint.no_comments]\n\
             level = \"deny\"\n\
             reason = \"baseline\"\n\
             [[workspace.rules.lint.no_comments.exempt]]\n\
             path = \"src/lib.rs\"\n\
             reason = \"legacy\"\n",
        )
        .unwrap();
        let error = Config::try_from_workspace_path(&path).unwrap_err();
        assert!(matches!(
            error,
            Error::WorkspaceRuleExempt {
                ref rule
            } if rule == "lint.no_comments"
        ));
        assert!(error.to_string().contains("exempt"), "{error}");
    }

    #[test]
    fn foreign_top_level_table_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\nmembers = []\n\
              [verdigris.lint]\nlevel = \"deny\"\n",
        )
        .unwrap();
        let parsed = Config::try_from_workspace_path(&path).unwrap();
        assert_eq!(parsed.workspace.members, Vec::<String>::new());
    }
}
