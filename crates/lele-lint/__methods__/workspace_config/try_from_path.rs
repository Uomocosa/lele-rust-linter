use std::path::Path;

use crate::Config;
use crate::Error;
use crate::WorkspaceConfig;

pub fn try_from_path(path: impl AsRef<Path>) -> Result<WorkspaceConfig, Error> {
    let parsed = Config::try_from_workspace_path(path.as_ref())?;
    Ok(WorkspaceConfig(parsed.workspace))
}

#[cfg(test)]
mod tests {
    use crate::WorkspaceConfig;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = [\"crates/lele-lint\"]\n").unwrap();
        let config = WorkspaceConfig::try_from_path(&path).unwrap();
        assert_eq!(config.members, vec!["crates/lele-lint"]);
        assert!(config.rules.is_empty());
    }

    #[test]
    fn accepts_path_buf_as_well_as_path() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\n").unwrap();
        let config = WorkspaceConfig::try_from_path(path.clone()).unwrap();
        assert_eq!(config.members, Vec::<String>::new());
    }
}
