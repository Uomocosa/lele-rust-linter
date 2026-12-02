use std::collections::HashSet;
use std::path::Path;
use std::path::PathBuf;

use crate::config;
use crate::ConfigSync;
use crate::Error;
use crate::Project;
use crate::WorkspaceConfig;

pub fn config_paths(explicit: Option<&Path>, project: &Project) -> Result<Vec<PathBuf>, Error> {
    let chosen = ConfigSync::config_path(explicit, project);
    match WorkspaceConfig::try_from_path(&chosen) {
        Ok(workspace) => {
            let root = chosen.parent().unwrap_or(Path::new(".")).to_path_buf();
            let mut paths = vec![chosen];
            for dir in workspace.member_dirs(&root)? {
                paths.push(dir.join(config::CONFIG_FILENAME));
            }
            let mut seen = HashSet::new();
            paths.retain(|path| seen.insert(ConfigSync::normalize_path(path)));
            Ok(paths)
        }
        Err(Error::Config(source))
            if {
                let message = source.to_string();
                message.contains("missing field `workspace`")
                    || message.contains("expected `workspace`")
            } =>
        {
            Ok(vec![chosen])
        }
        Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => Ok(vec![chosen]),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::config_paths;
    use crate::Project;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[lele.project]\n").unwrap();
        let project = Project::default();
        assert_eq!(config_paths(Some(&path), &project).unwrap(), vec![path]);
    }

    #[test]
    fn dot_member_does_not_duplicate_the_workspace_config() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = [\".\"]\n").unwrap();
        let paths = config_paths(Some(&path), &Project::default()).unwrap();
        assert_eq!(paths, vec![path]);
    }

    #[test]
    fn workspace_paths_include_members() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = [\"crates/demo\"]\n").unwrap();
        let member_dir = dir.path().join("crates").join("demo");
        std::fs::create_dir_all(&member_dir).unwrap();
        let paths = config_paths(Some(&path), &Project::default()).unwrap();
        assert_eq!(paths, vec![path, member_dir.join("lele.toml")]);
    }
}
