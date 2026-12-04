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
        let content = std::fs::read_to_string(&path).map_err(Error::Io)?;
        let skips = match toml::from_str::<toml::Value>(&content) {
            Ok(value) => value.get("workspace").is_none(),
            Err(_) => false,
        };
        if skips {
            continue;
        }
        let found = WorkspaceConfig::try_from_path(&path)?;
        return Ok((found, dir.to_path_buf()));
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
    fn skips_non_workspace_configs_while_walking_up() {
        let dir = tempfile::tempdir().unwrap();
        let member = dir.path().join("crates").join("lele-lint");
        std::fs::create_dir_all(&member).unwrap();
        std::fs::write(member.join("lele.toml"), "[package]\n").unwrap();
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

    #[test]
    fn malformed_workspace_above_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let member = dir.path().join("crates").join("demo");
        std::fs::create_dir_all(&member).unwrap();
        std::fs::write(dir.path().join("lele.toml"), "[workspace]\nmembers = [\n").unwrap();
        assert!(WorkspaceConfig::find_start(&member).is_err());
    }

    #[test]
    fn workspace_table_with_bad_field_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lele.toml"), "[workspace]\nunknown = 1\n").unwrap();
        let error = WorkspaceConfig::find_start(dir.path()).unwrap_err();
        assert!(error.to_string().contains("config error"), "{error}");
    }
}
