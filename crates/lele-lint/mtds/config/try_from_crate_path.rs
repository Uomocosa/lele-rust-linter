use std::path::Path;

use crate::CrateToml;
use crate::Error;

pub fn try_from_crate_path(path: &Path) -> Result<CrateToml, Error> {
    let content = std::fs::read_to_string(path).map_err(Error::Io)?;
    Ok(toml::from_str(&content)?)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::Config;
    use crate::Requirement;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[package]\n\
             depends_on = [\"lele-snake-case\"]\n\
             \n\
             [rules.lint.no_allow_attributes]\n\
             workspace = true\n\
             reason = \"local override\"\n\
             \n\
             [[rules.lint.no_allow_attributes.exempt]]\n\
             allow = \"clippy::panic_in_result_fn\"\n\
             file = \"src/lib.rs\"\n\
             reason = \"probe\"\n\
             \n\
             [[boundary]]\n\
             name = \"session\"\n\
             why = \"pure\"\n\
             folders = [\"src/common\"]\n\
             cannot_use = [\"tokio\"]\n\
             require = \"honest\"\n\
             \n\
             [[flat_dir]]\n\
             path = \"src/rules\"\n\
             reason = \"one file per rule\"\n\
             \n\
             [layout]\n\
             roots = [\"src\"]\n",
        )
        .unwrap();
        let parsed = Config::try_from_crate_path(&path).unwrap();
        assert_eq!(parsed.package.depends_on, vec!["lele-snake-case"]);
        let rule = parsed
            .rules
            .get("lint")
            .and_then(|rules| rules.get("no_allow_attributes"))
            .unwrap();
        assert_eq!(rule.workspace, Some(true));
        assert_eq!(rule.exempt.len(), 1);
        let boundary = &parsed.boundary[0];
        assert_eq!(boundary.folders, vec![PathBuf::from("src/common")]);
        assert_eq!(boundary.require, Some(Requirement::Honest));
        assert_eq!(parsed.flat_dir[0].path.to_str(), Some("src/rules"));
        assert_eq!(parsed.layout.roots, vec![PathBuf::from("src")]);
    }

    #[test]
    fn crate_file_accepts_empty_package_section() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[package]\n").unwrap();
        let parsed = Config::try_from_crate_path(&path).unwrap();
        assert_eq!(parsed.package.depends_on, Vec::<String>::new());
    }

    #[test]
    fn rejects_unknown_crate_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[package]\nunknown = 1\n").unwrap();
        let error = Config::try_from_crate_path(&path).unwrap_err();
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("unknown"), "{source}");
    }

    #[test]
    fn rejects_unknown_crate_rule_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[rules.lint.no_comments]\n\
             level = \"deny\"\n\
             unknown = 1\n",
        )
        .unwrap();
        let error = Config::try_from_crate_path(&path).unwrap_err();
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("unknown"), "{source}");
    }

    #[test]
    fn foreign_top_level_table_is_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[package]\n\
              [verdigris]\nlevel = \"deny\"\n",
        )
        .unwrap();
        let parsed = Config::try_from_crate_path(&path).unwrap();
        assert_eq!(parsed.package.depends_on, Vec::<String>::new());
    }

    #[test]
    fn rejects_removed_inherit_all_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[package]\ninherit_all = true\n").unwrap();
        let error = Config::try_from_crate_path(&path).unwrap_err();
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("unknown field `inherit_all`"), "{source}");
    }
}
