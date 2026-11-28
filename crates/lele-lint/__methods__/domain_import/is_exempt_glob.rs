use std::path::Path;

use crate::rules;
use crate::Project;

pub fn is_exempt_glob(item_use: &syn::ItemUse, project: &Project, rel_path: &Path) -> bool {
    let mut tree = &item_use.tree;
    let is_glob = loop {
        match tree {
            syn::UseTree::Path(path) => tree = &path.tree,
            syn::UseTree::Glob(_) => break true,
            syn::UseTree::Name(_) | syn::UseTree::Rename(_) | syn::UseTree::Group(_) => {
                break false;
            }
        }
    };
    if !is_glob {
        return false;
    }
    let segments = rules::domain_import::DomainImport::collect_use_segments(&item_use.tree);
    if segments.first().is_some_and(|first| first == "crate") {
        let module = segments
            .get(1..)
            .map_or(String::new(), |rest| rest.join("::"));
        let base = project.config_base();
        let prefix = rules::boundary_imports::BoundaryImports::base_prefix(project, &base);
        let rel = rules::flat_dir::FlatDir::crate_relative_path(project, rel_path);
        return project.glob_imports.iter().any(|entry| {
            entry.module == module
                && entry
                    .folders
                    .iter()
                    .any(|folder| rel.starts_with(folder.strip_prefix(&prefix).unwrap_or(folder)))
        });
    }
    false
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::path::PathBuf;

    use syn::parse_quote;

    use super::is_exempt_glob;
    use crate::GlobImportEntry;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = Project {
            glob_imports: vec![GlobImportEntry {
                module: "testing::prelude".to_string(),
                folders: vec![PathBuf::from("src/cards")],
                reason: "Card fixtures read like oracle text.".to_string(),
            }],
            ..Project::default()
        };
        let glob: syn::ItemUse = parse_quote! { use crate::testing::prelude::*; };
        assert!(is_exempt_glob(&glob, &project, Path::new("cards/a.rs")));
        assert!(!is_exempt_glob(&glob, &project, Path::new("other/b.rs")));
        let other: syn::ItemUse = parse_quote! { use crate::other::*; };
        assert!(!is_exempt_glob(&other, &project, Path::new("cards/a.rs")));
        let plain: syn::ItemUse = parse_quote! { use crate::testing::prelude; };
        assert!(!is_exempt_glob(&plain, &project, Path::new("cards/a.rs")));
    }
}
