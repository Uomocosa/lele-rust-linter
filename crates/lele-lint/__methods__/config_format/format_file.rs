use std::path::Path;

use crate::config;
use crate::ConfigFormat;
use crate::Error;
use crate::IsChanged;
use crate::WorkspaceConfig;

pub fn format_file(path: &Path, check: bool) -> Result<IsChanged, Error> {
    let mut targets = vec![path.to_path_buf()];
    if let Ok(workspace) = WorkspaceConfig::try_from_path(path) {
        let root = path.parent().unwrap_or(Path::new("."));
        for member_dir in workspace.member_dirs(root)? {
            let member_path = member_dir.join(config::CONFIG_FILENAME);
            if member_path.is_file() {
                targets.push(member_path);
            }
        }
    }
    let mut changed = false;
    for target in &targets {
        let original = std::fs::read_to_string(target)?;
        let formatted = ConfigFormat::format_text(&original)?;
        changed = changed || formatted != original;
        if !check && formatted != original {
            std::fs::write(target, &formatted)?;
        }
    }
    Ok(IsChanged(changed))
}

#[cfg(test)]
mod tests {
    use super::format_file;
    use crate::IsChanged;

    const UNORDERED: &str =
        "[honesty]\nrequire_honest = true\n\n[lele.project]\nexclude = [\"target\"]\n";

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, UNORDERED).unwrap();

        let first = format_file(&path, false).unwrap();
        assert_eq!(first, IsChanged(true));
        let rewritten = std::fs::read_to_string(&path).unwrap();
        assert!(
            rewritten.find("[lele.project]").unwrap() < rewritten.find("[honesty]").unwrap(),
            "{rewritten}"
        );

        let second = format_file(&path, false).unwrap();
        assert_eq!(second, IsChanged(false));
    }

    #[test]
    fn check_mode_does_not_write() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, UNORDERED).unwrap();

        let is_changed = format_file(&path, true).unwrap();
        assert_eq!(is_changed, IsChanged(true));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), UNORDERED);
    }

    #[test]
    fn workspace_file_formats_members() {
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
            "# LELECORE006 · Usage.\n[rules.lint.test_usage]\nlevel = \"deny\"\n\n[package]\ninherit_all = false\n",
        )
        .unwrap();
        let changed = format_file(&workspace_path, false).unwrap();
        assert_eq!(changed, IsChanged(true));
        let rewritten = std::fs::read_to_string(&member_path).unwrap();
        let package = rewritten.find("[package]").unwrap();
        let rules = rewritten.find("[rules.lint.test_usage]").unwrap();
        assert!(package < rules, "{rewritten}");
        assert_eq!(
            format_file(&workspace_path, false).unwrap(),
            IsChanged(false)
        );
    }
}
