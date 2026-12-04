use std::path::Path;
use std::path::PathBuf;

use crate::rules;
use crate::Project;

pub fn is_in_rule_folders(project: &Project, folders: &[PathBuf], rel_path: &Path) -> bool {
    if folders.is_empty() {
        return false;
    }
    let rel = rules::flat_dir::FlatDir::crate_relative_path(project, rel_path);
    let base = project.config_base();
    let prefix = rules::boundary_imports::BoundaryImports::base_prefix(project, &base);
    folders.iter().any(|folder| {
        let resolved = folder.strip_prefix(&prefix).unwrap_or(folder);
        rel.starts_with(resolved)
    })
}

#[cfg(test)]
mod tests {
    use super::is_in_rule_folders;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = Project::default();
        let folders = vec![std::path::PathBuf::from("src/logic")];
        assert!(is_in_rule_folders(
            &project,
            &folders,
            std::path::Path::new("logic/count.rs")
        ));
        assert!(!is_in_rule_folders(
            &project,
            &folders,
            std::path::Path::new("terms/amount.rs")
        ));
        assert!(!is_in_rule_folders(
            &project,
            &[],
            std::path::Path::new("logic/count.rs")
        ));
    }
}
