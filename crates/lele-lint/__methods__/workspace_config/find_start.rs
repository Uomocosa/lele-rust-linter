use std::path::Path;
use std::path::PathBuf;

use serde::de::Error as _;

use crate::config;
use crate::Error;
use crate::WorkspaceConfig;

pub fn find_start(start: &Path) -> Result<(WorkspaceConfig, PathBuf), Error> {
    for dir in start.ancestors() {
        let path = dir.join(config::CONFIG_FILENAME);
        if !path.is_file() {
            continue;
        }
        if let Ok(config) = WorkspaceConfig::try_from_path(&path) {
            return Ok((config, dir.to_path_buf()));
        }
    }
    Err(toml::de::Error::custom(format!(
        "no [workspace] section found in {} or any parent directory",
        start.display()
    ))
    .into())
}

#[cfg(test)]
mod tests {
    use crate::WorkspaceConfig;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let member = dir.path().join("crates").join("lele-lint");
        std::fs::create_dir_all(&member).unwrap();
        std::fs::write(
            dir.path().join("lele.toml"),
            "[workspace]\nmembers = [\"crates/lele-lint\"]\n",
        )
        .unwrap();
        let (config, root) = WorkspaceConfig::find_start(&member).unwrap();
        assert_eq!(root, dir.path());
        assert_eq!(config.members, vec!["crates/lele-lint"]);
    }

    #[test]
    fn skips_legacy_configs_while_walking_up() {
        let dir = tempfile::tempdir().unwrap();
        let member = dir.path().join("crates").join("lele-lint");
        std::fs::create_dir_all(&member).unwrap();
        std::fs::write(member.join("lele.toml"), "[lele.project]\n").unwrap();
        std::fs::write(dir.path().join("lele.toml"), "[workspace]\n").unwrap();
        let (_, root) = WorkspaceConfig::find_start(&member).unwrap();
        assert_eq!(root, dir.path());
    }

    #[test]
    fn reports_missing_workspace() {
        let dir = tempfile::tempdir().unwrap();
        let error = WorkspaceConfig::find_start(dir.path()).unwrap_err();
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("no [workspace] section found"), "{source}");
    }
}
