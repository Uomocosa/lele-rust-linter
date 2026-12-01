use std::path::Path;

use crate::config;
use crate::traits::Rule;
use crate::ConfigSync;
use crate::Error;
use crate::SyncOutcome;
use crate::WorkspaceConfig;

pub fn synchronize(
    rules: &[Box<dyn Rule>],
    path: &Path,
    check: bool,
) -> Result<SyncOutcome, Error> {
    match WorkspaceConfig::try_from_path(path) {
        Ok(workspace) => {
            let root = path.parent().unwrap_or(Path::new("."));
            let mut member_paths = Vec::new();
            for dir in workspace.member_dirs(root)? {
                let member = dir.join(config::CONFIG_FILENAME);
                if !member.is_file() {
                    return Err(Error::MissingCrateConfig(member));
                }
                member_paths.push(member);
            }
            return ConfigSync::synchronize_workspace(rules, path, &member_paths, check);
        }
        Err(Error::Config(source))
            if {
                let message = source.to_string();
                message.contains("missing field `workspace`")
                    || message.contains("expected `workspace`")
            } => {}
        Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    let original = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(Error::Io(error)),
    };
    let (updated, outcome) = ConfigSync::sync_text(rules, &original)?;
    if check || updated == original {
        return Ok(outcome);
    }
    std::fs::write(path, updated).map_err(Error::Io)?;
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::synchronize;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        let outcome = synchronize(&linter.rules, &path, false).unwrap();
        assert!(outcome.is_header_added);
        assert_ne!(outcome.missing, Vec::<String>::new());
        let reread = synchronize(&linter.rules, &path, true).unwrap();
        assert_eq!(reread.missing, Vec::<String>::new());
        assert_eq!(reread.refreshed, Vec::<String>::new());
        assert!(!reread.is_header_added);
    }

    #[test]
    fn check_on_stale_file_reports_without_writing() {
        let linter = Linter::default();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[lele.project]\n").unwrap();
        let outcome = synchronize(&linter.rules, &path, true).unwrap();
        assert_ne!(outcome.missing, Vec::<String>::new());
        assert!(outcome.is_header_added);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "[lele.project]\n");
    }

    #[test]
    fn workspace_file_syncs_members_too() {
        let linter = Linter::default();
        let dir = tempfile::tempdir().unwrap();
        let workspace_path = dir.path().join("lele.toml");
        std::fs::write(
            &workspace_path,
            "[workspace]\nmembers = [\"crates/demo\"]\n",
        )
        .unwrap();
        let member_dir = dir.path().join("crates").join("demo");
        std::fs::create_dir_all(&member_dir).unwrap();
        let member_path = member_dir.join("lele.toml");
        std::fs::write(
            &member_path,
            "[rules.lint.test_usage]\nlevel = \"deny\"\nreason = \"local baseline\"\n",
        )
        .unwrap();
        let outcome = synchronize(&linter.rules, &workspace_path, false).unwrap();
        assert!(outcome
            .missing
            .iter()
            .any(|name| name.contains("test_usage")));
        assert!(std::fs::read_to_string(&member_path)
            .unwrap()
            .contains("# LELE"));
        let rerun = synchronize(&linter.rules, &workspace_path, true).unwrap();
        assert_eq!(rerun.missing, Vec::<String>::new());
        assert_eq!(rerun.refreshed, Vec::<String>::new());
    }

    #[test]
    fn missing_member_file_is_a_hard_error() {
        use crate::Error;
        let linter = Linter::default();
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("crates").join("demo")).unwrap();
        let workspace_path = dir.path().join("lele.toml");
        std::fs::write(
            &workspace_path,
            "[workspace]\nmembers = [\"crates/demo\"]\n",
        )
        .unwrap();
        let error = synchronize(&linter.rules, &workspace_path, false).unwrap_err();
        assert!(matches!(error, Error::MissingCrateConfig(_)));
        assert!(error.to_string().contains("lele.toml"));
    }
}
