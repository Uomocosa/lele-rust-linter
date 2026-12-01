use std::path::Path;
use std::path::PathBuf;

use serde::de::Error as _;

use crate::Error;
use crate::WorkspaceConfig;

pub fn member_dirs(config: &WorkspaceConfig, root: &Path) -> Result<Vec<PathBuf>, Error> {
    let excluded: Vec<PathBuf> = config.exclude.iter().map(|path| root.join(path)).collect();
    let mut dirs = Vec::new();
    for member in &config.members {
        if member.contains('*') || member.contains('?') || member.contains('[') {
            let Some(prefix) = member.strip_suffix("/*") else {
                return Err(Error::UnsupportedMemberPattern {
                    pattern: member.clone(),
                });
            };
            if prefix.contains(['*', '?', '[']) {
                return Err(Error::UnsupportedMemberPattern {
                    pattern: member.clone(),
                });
            }
            let parent = root.join(prefix);
            if !parent.is_dir() {
                return Err(toml::de::Error::custom(format!(
                    "workspace member pattern `{member}` points at no directory: {}",
                    parent.display()
                ))
                .into());
            }
            let mut children = std::fs::read_dir(&parent)
                .map_err(Error::Io)?
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.is_dir())
                .collect::<Vec<_>>();
            children.sort();
            for child in children {
                if !excluded.contains(&child) {
                    dirs.push(child);
                }
            }
            continue;
        }
        let dir = root.join(member);
        if excluded.contains(&dir) {
            continue;
        }
        if !dir.is_dir() {
            return Err(toml::de::Error::custom(format!(
                "workspace member `{member}` is not a directory: {}",
                dir.display()
            ))
            .into());
        }
        dirs.push(dir);
    }
    Ok(dirs)
}

#[cfg(test)]
mod tests {
    use crate::Error;
    use crate::WorkspaceConfig;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("crates").join("alpha")).unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = [\"crates/alpha\"]\n").unwrap();
        let config = WorkspaceConfig::try_from_path(&path).unwrap();
        let dirs = config.member_dirs(dir.path()).unwrap();
        assert_eq!(dirs, vec![dir.path().join("crates").join("alpha")]);
    }

    #[test]
    fn resolves_members_and_applies_exclude() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("crates").join("alpha")).unwrap();
        std::fs::create_dir_all(dir.path().join("crates").join("beta")).unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\n\
             members = [\"crates/alpha\", \"crates/beta\"]\n\
             exclude = [\"crates/beta\"]\n",
        )
        .unwrap();
        let config = WorkspaceConfig::try_from_path(&path).unwrap();
        let dirs = config.member_dirs(dir.path()).unwrap();
        assert_eq!(dirs, vec![dir.path().join("crates").join("alpha")]);
    }

    #[test]
    fn expands_trailing_star_into_subdirectories() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("crates").join("alpha")).unwrap();
        std::fs::create_dir_all(dir.path().join("crates").join("beta")).unwrap();
        std::fs::write(dir.path().join("crates").join("notes.txt"), "not a crate").unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(
            &path,
            "[workspace]\n\
             members = [\"crates/*\"]\n\
             exclude = [\"crates/beta\"]\n",
        )
        .unwrap();
        let config = WorkspaceConfig::try_from_path(&path).unwrap();
        let dirs = config.member_dirs(dir.path()).unwrap();
        assert_eq!(dirs, vec![dir.path().join("crates").join("alpha")]);
    }

    #[test]
    fn rejects_other_glob_syntax() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = [\"crates/a*\"]\n").unwrap();
        let config = WorkspaceConfig::try_from_path(&path).unwrap();
        let error = config.member_dirs(dir.path()).unwrap_err();
        assert!(matches!(error, Error::UnsupportedMemberPattern { .. }));
        assert!(error.to_string().contains("crates/a*"));
    }

    #[test]
    fn reports_missing_member_directory() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lele.toml");
        std::fs::write(&path, "[workspace]\nmembers = [\"crates/missing\"]\n").unwrap();
        let config = WorkspaceConfig::try_from_path(&path).unwrap();
        let error = config.member_dirs(dir.path()).unwrap_err();
        let source = std::error::Error::source(&error)
            .map(ToString::to_string)
            .unwrap_or_default();
        assert!(source.contains("is not a directory"), "{source}");
    }
}
