use std::path::Path;
use std::path::PathBuf;

use crate::traits::Rule;
use crate::ConfigSync;
use crate::Error;
use crate::SyncOutcome;

pub fn synchronize_workspace(
    rules: &[Box<dyn Rule>],
    workspace_path: &Path,
    member_paths: &[PathBuf],
    check: bool,
) -> Result<SyncOutcome, Error> {
    let workspace_text = std::fs::read_to_string(workspace_path).map_err(Error::Io)?;
    let (updated_workspace, mut combined) =
        ConfigSync::sync_workspace_text(rules, &workspace_text)?;
    if !check && updated_workspace != workspace_text {
        std::fs::write(workspace_path, updated_workspace).map_err(Error::Io)?;
    }
    for member_path in member_paths {
        let member_text = std::fs::read_to_string(member_path).map_err(Error::Io)?;
        let (updated_member, outcome) = ConfigSync::sync_member_text(rules, &member_text)?;
        if !check && updated_member != member_text {
            std::fs::write(member_path, updated_member).map_err(Error::Io)?;
        }
        combined.missing.extend(outcome.missing);
        combined.refreshed.extend(outcome.refreshed);
        combined.is_header_added = combined.is_header_added || outcome.is_header_added;
    }
    Ok(combined)
}

#[cfg(test)]
mod tests {
    use super::synchronize_workspace;
    use crate::Linter;

    #[test]
    fn test_usage() {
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
        let outcome = synchronize_workspace(
            &linter.rules,
            &workspace_path,
            std::slice::from_ref(&member_path),
            false,
        )
        .unwrap();
        assert!(outcome
            .missing
            .iter()
            .any(|name| name.contains("test_usage")));
        let rerun =
            synchronize_workspace(&linter.rules, &workspace_path, &[member_path], true).unwrap();
        assert_eq!(rerun.missing, Vec::<String>::new());
        assert_eq!(rerun.refreshed, Vec::<String>::new());
    }

    #[test]
    fn check_mode_does_not_write_members() {
        let linter = Linter::default();
        let dir = tempfile::tempdir().unwrap();
        let workspace_path = dir.path().join("lele.toml");
        std::fs::write(&workspace_path, "[workspace]\n").unwrap();
        let member_path = dir.path().join("member.toml");
        std::fs::write(&member_path, "[package]\n").unwrap();
        let before = std::fs::read_to_string(&member_path).unwrap();
        synchronize_workspace(
            &linter.rules,
            &workspace_path,
            std::slice::from_ref(&member_path),
            true,
        )
        .unwrap();
        assert_eq!(std::fs::read_to_string(&member_path).unwrap(), before);
    }
}
