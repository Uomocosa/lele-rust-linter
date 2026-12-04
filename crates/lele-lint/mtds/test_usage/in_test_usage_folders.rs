use std::path::Path;

use crate::rules;
use crate::Project;

pub fn in_test_usage_folders(project: &Project, rel_path: &Path) -> bool {
    if project.test_usage_folders.is_empty() {
        return false;
    }
    let rel = rules::flat_dir::FlatDir::crate_relative_path(project, rel_path);
    let base = project.config_base();
    let prefix = rules::boundary_imports::BoundaryImports::base_prefix(project, &base);
    project.test_usage_folders.iter().any(|folder| {
        let resolved = folder.strip_prefix(&prefix).unwrap_or(folder);
        rel.starts_with(resolved)
    })
}

#[cfg(test)]
mod tests {
    use super::in_test_usage_folders;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = Project {
            test_usage_folders: vec![std::path::PathBuf::from("src/logic")],
            ..Project::default()
        };
        assert!(in_test_usage_folders(
            &project,
            std::path::Path::new("logic/count.rs")
        ));
        assert!(!in_test_usage_folders(
            &project,
            std::path::Path::new("terms/amount.rs")
        ));
        assert!(!in_test_usage_folders(
            &Project::default(),
            std::path::Path::new("logic/count.rs")
        ));
    }
}
