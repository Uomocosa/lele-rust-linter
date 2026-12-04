use crate::rules;
use crate::Entry;
use crate::EntryKind;
use crate::Project;
use crate::RuleViolation;

const STALE_FOLDER_NAMES: [&str; 2] = ["methods", "__methods__"];
const DEFAULT_FOLDER_NAME: &str = "mtds";

pub fn check_stale_methods_folder(project: &Project) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for name in STALE_FOLDER_NAMES {
        let stale = project.root.join(name);
        let Ok(entries) = Entry::walk(&stale, &stale) else {
            continue;
        };
        let configured = project
            .methods_dir
            .as_ref()
            .is_some_and(|methods_dir| *methods_dir == stale);
        if configured
            || !entries.iter().any(|entry| {
                entry.kind == EntryKind::File
                    && entry
                        .relative_path
                        .extension()
                        .is_some_and(|ext| ext == "rs")
            })
        {
            continue;
        }
        violations.push(RuleViolation::from_file(
            stale,
            rules::methods_layout::MethodsLayout::CODE,
            format!(
                "crate-root folder `{name}/` holds delegate bodies — rename it with `git mv {name} {DEFAULT_FOLDER_NAME}` and update the `#[path]` mount to `#[path = \"../{DEFAULT_FOLDER_NAME}/mod.rs\"]`"
            ),
        ));
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::check_stale_methods_folder;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let (_dir, project) = testing::stale_methods_project(None);
        let violations = check_stale_methods_folder(&project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].file.ends_with(super::STALE_FOLDER_NAMES[0]));
        assert_eq!(violations[0].code, "LELECORE014");
        assert!(violations[0].message.contains("git mv methods mtds"));
        assert!(violations[0]
            .message
            .contains("`#[path = \"../mtds/mod.rs\"]`"));

        let dir = tempfile::tempdir().unwrap();
        let stale = dir.path().join(super::STALE_FOLDER_NAMES[1]);
        std::fs::create_dir_all(&stale).unwrap();
        std::fs::write(stale.join("spin.rs"), "pub fn spin() {}\n").unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        let violations = check_stale_methods_folder(&project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].file.ends_with(super::STALE_FOLDER_NAMES[1]));
        assert!(violations[0].message.contains("git mv __methods__ mtds"));
        assert!(violations[0]
            .message
            .contains("`#[path = \"../mtds/mod.rs\"]`"));
    }

    #[test]
    fn test_usage_skip_when_folder_is_the_configured_methods_root() {
        let (_dir, project) = testing::stale_methods_project(Some(super::STALE_FOLDER_NAMES[0]));
        assert!(check_stale_methods_folder(&project).is_empty());
    }

    #[test]
    fn test_usage_empty_folder_reports_nothing() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(super::STALE_FOLDER_NAMES[0])).unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        assert!(check_stale_methods_folder(&project).is_empty());
    }

    #[test]
    fn test_usage_no_folder_reports_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        assert!(check_stale_methods_folder(&project).is_empty());
    }

    #[test]
    fn test_usage_marker_files_without_rs_report_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join(super::STALE_FOLDER_NAMES[0]);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("notes.md"), "x").unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        assert!(check_stale_methods_folder(&project).is_empty());
    }
}
