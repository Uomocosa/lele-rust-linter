use std::path::Path;

use crate::rules;
use crate::Project;

pub fn is_listed_prelude(project: &Project, mod_rs_path: &Path) -> bool {
    let rel = rules::flat_dir::FlatDir::crate_relative_path(project, mod_rs_path);
    let base = project.config_base();
    let prefix = rules::boundary_imports::BoundaryImports::base_prefix(project, &base);
    project.preludes.iter().any(|entry| {
        let resolved = entry.path.strip_prefix(&prefix).unwrap_or(&entry.path);
        if resolved.extension().is_some_and(|ext| ext == "rs") {
            return rel == resolved;
        }
        if mod_rs_path.file_name().is_some_and(|name| name != "mod.rs") {
            return false;
        }
        let Some(parent) = rel.parent() else {
            return false;
        };
        parent == resolved
    })
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use super::is_listed_prelude;
    use crate::PreludeEntry;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = Project {
            preludes: vec![PreludeEntry {
                path: PathBuf::from("src/prelude"),
                reason: String::from("Card DSL names in one place."),
            }],
            ..Project::default()
        };
        assert!(is_listed_prelude(&project, Path::new("prelude/mod.rs")));
        assert!(!is_listed_prelude(&project, Path::new("prelude/cards.rs")));
        assert!(!is_listed_prelude(&project, Path::new("stock/mod.rs")));
        assert!(!is_listed_prelude(
            &Project::default(),
            Path::new("prelude/mod.rs")
        ));
    }

    #[test]
    fn test_usage_file_entry_matches_the_file() {
        let project = Project {
            preludes: vec![PreludeEntry {
                path: PathBuf::from("src/prelude.rs"),
                reason: String::from("Card DSL names in one place."),
            }],
            ..Project::default()
        };
        assert!(is_listed_prelude(&project, Path::new("prelude.rs")));
        assert!(!is_listed_prelude(&project, Path::new("prelude/mod.rs")));
        assert!(!is_listed_prelude(&project, Path::new("stock.rs")));
    }
}
