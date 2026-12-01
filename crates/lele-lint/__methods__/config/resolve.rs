use std::path::Path;
use std::path::PathBuf;

use crate::Config;
use crate::Error;
use crate::Linter;
use crate::Project;
use crate::WorkspaceConfig;

pub fn resolve(
    linter: &Linter,
    explicit: Option<&Path>,
    project: &Project,
) -> Result<(Config, PathBuf), Error> {
    let project_root = project.root.as_path();
    if let Some(path) = explicit {
        match WorkspaceConfig::try_from_path(path) {
            Ok(workspace) => {
                return Config::resolve_for_crate(linter, &workspace, project_root);
            }
            Err(Error::Config(source))
                if {
                    let message = source.to_string();
                    message.contains("missing field `workspace`")
                        || message.contains("expected `workspace`")
                } => {}
            Err(error) => return Err(error),
        }
        return Config::resolve_standalone(linter, path, project_root);
    }
    if let Ok((workspace, _)) = WorkspaceConfig::find_start(project_root) {
        return Config::resolve_for_crate(linter, &workspace, project_root);
    }
    let cwd = std::env::current_dir()
        .ok()
        .map(|dir| dir.join("lele.toml"))
        .filter(|path| path.exists());
    match cwd {
        Some(path) => Config::load_at(&path, project_root),
        None => Ok((project.load_config()?, project_root.to_path_buf())),
    }
}

#[cfg(test)]
mod tests {
    use super::resolve;
    use crate::Config;
    use crate::Error;
    use crate::Linter;
    use crate::Project;
    use crate::RuleLevel;
    use crate::WorkspaceConfig;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[lele.project]\n").unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        let linter = Linter::default();
        let (config, config_dir) = resolve(&linter, Some(&path), &project).unwrap();
        assert!(config.as_ref().is_some());
        assert_eq!(config_dir, dir.path().canonicalize().unwrap());
    }

    #[test]
    fn workspace_explicit_config_resolves_the_crate_file() {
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
            "[rules.lint.test_usage]\nlevel = \"off\"\nreason = \"local choice\"\n",
        )
        .unwrap();
        let project = Project {
            root: crate_dir.clone(),
            ..Project::default()
        };
        let linter = Linter::default();
        let (config, config_dir) = resolve(&linter, Some(&workspace_path), &project).unwrap();
        assert_eq!(config_dir, crate_dir.canonicalize().unwrap());
        let section = config.as_ref().unwrap();
        assert_eq!(
            section.rules["lint"]["test_usage"].level,
            Some(RuleLevel::Off)
        );
        assert!(Config::is_synthesized_off(
            &section.rules["lint"]["no_comments"]
        ));
    }

    #[test]
    fn workspace_found_above_resolves_without_explicit_config() {
        let root = tempfile::tempdir().unwrap();
        let crate_dir = root.path().join("crates").join("demo");
        std::fs::create_dir_all(&crate_dir).unwrap();
        std::fs::write(
            root.path().join("lele.toml"),
            "[workspace]\n\
              members = [\"crates/demo\"]\n\
              [workspace.rules.lint.test_usage]\n\
              level = \"deny\"\nreason = \"workspace baseline\"\n",
        )
        .unwrap();
        std::fs::write(
            crate_dir.join("lele.toml"),
            "[rules.lint.test_usage]\nworkspace = true\n",
        )
        .unwrap();
        let project = Project {
            root: crate_dir.clone(),
            ..Project::default()
        };
        let linter = Linter::default();
        let (config, config_dir) = resolve(&linter, None, &project).unwrap();
        assert_eq!(config_dir, crate_dir.canonicalize().unwrap());
        let section = config.as_ref().unwrap();
        assert_eq!(
            section.rules["lint"]["test_usage"].level,
            Some(RuleLevel::Deny)
        );
    }

    #[test]
    fn explicit_standalone_config_resolves_the_crate_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[package]\ninherit_all = false\n\
             [rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"local baseline\"\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        let linter = Linter::default();
        let (config, config_dir) = resolve(&linter, Some(&path), &project).unwrap();
        assert_eq!(config_dir, dir.path().canonicalize().unwrap());
        let section = config.as_ref().unwrap();
        assert_eq!(
            section.rules["lint"]["test_usage"].level,
            Some(RuleLevel::Deny)
        );
        assert!(Config::is_synthesized_off(
            &section.rules["lint"]["no_comments"]
        ));
    }

    #[test]
    fn workspace_file_without_crate_file_errors() {
        let root = tempfile::tempdir().unwrap();
        let crate_dir = root.path().join("crates").join("demo");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let workspace_path = root.path().join("lele.toml");
        std::fs::write(
            &workspace_path,
            "[workspace]\nmembers = [\"crates/demo\"]\n",
        )
        .unwrap();
        let project = Project {
            root: crate_dir,
            ..Project::default()
        };
        let linter = Linter::default();
        assert!(resolve(&linter, Some(&workspace_path), &project).is_err());
    }

    #[test]
    fn workspace_exempt_error_is_propagated() {
        let root = tempfile::tempdir().unwrap();
        let crate_dir = root.path().join("crates").join("demo");
        std::fs::create_dir_all(&crate_dir).unwrap();
        let workspace_path = root.path().join("lele.toml");
        std::fs::write(
            &workspace_path,
            "[workspace]\n\
             [workspace.rules.lint.test_usage]\n\
             level = \"deny\"\n\
             [[workspace.rules.lint.test_usage.exempt]]\n\
             path = \"src/x\"\nreason = \"legacy\"\n",
        )
        .unwrap();
        let project = Project {
            root: crate_dir,
            ..Project::default()
        };
        let linter = Linter::default();
        let error = resolve(&linter, Some(&workspace_path), &project).unwrap_err();
        assert!(matches!(error, Error::WorkspaceRuleExempt { .. }));
    }

    #[test]
    fn workspace_config_is_detected_from_the_explicit_path() {
        let root = tempfile::tempdir().unwrap();
        let workspace_path = root.path().join("lele.toml");
        std::fs::write(&workspace_path, "[workspace]\nmembers = []\n").unwrap();
        assert!(WorkspaceConfig::try_from_path(&workspace_path).is_ok());
    }
}
