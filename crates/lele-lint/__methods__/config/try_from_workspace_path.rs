use std::path::Path;

use serde::de::Error as _;

use crate::Error;
use crate::WorkspaceToml;

pub fn try_from_workspace_path(path: &Path) -> Result<WorkspaceToml, Error> {
    let content = std::fs::read_to_string(path).map_err(Error::Io)?;
    let parsed: WorkspaceToml = toml::from_str(&content)?;
    for (namespace, rules) in &parsed.workspace.rules {
        for (name, table) in rules {
            if !table.exempt.is_empty() {
                let rule = format!("{namespace}.{name}");
                let message = format!("`exempt` is not allowed in `[workspace.rules.{rule}]`");
                return Err(Error::BadRuleExempt {
                    rule,
                    source: toml::de::Error::custom(message),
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
        assert!(error.to_string().contains("lint.no_comments"), "{error}");
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("exempt"), "{source}");
    }
}
