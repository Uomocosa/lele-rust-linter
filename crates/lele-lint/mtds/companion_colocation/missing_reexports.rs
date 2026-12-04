use std::collections::BTreeSet;

pub fn missing_reexports(folder_mod: &syn::File, companions: &[String]) -> Vec<String> {
    fn recursion(tree: &syn::UseTree, out: &mut Vec<String>) {
        match tree {
            syn::UseTree::Name(name) => out.push(name.ident.to_string()),
            syn::UseTree::Rename(rename) => out.push(rename.rename.to_string()),
            syn::UseTree::Glob(_) => {}
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    recursion(tree, out);
                }
            }
            syn::UseTree::Path(path) => recursion(&path.tree, out),
        }
    }

    let mut reexported: BTreeSet<String> = BTreeSet::new();
    for item in &folder_mod.items {
        let syn::Item::Use(use_item) = item else {
            continue;
        };
        if !matches!(use_item.vis, syn::Visibility::Public(_)) {
            continue;
        }
        let mut names = Vec::new();
        recursion(&use_item.tree, &mut names);
        reexported.extend(names);
    }
    companions
        .iter()
        .filter(|companion| !reexported.contains(*companion))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::missing_reexports;

    #[test]
    fn test_usage() {
        let folder_mod: syn::File = syn::parse_str("pub mod host; pub use host::Alpha;").unwrap();
        let missing = missing_reexports(&folder_mod, &["Alpha".to_string(), "Beta".to_string()]);
        assert_eq!(missing, vec![String::from("Beta")]);
    }

    #[test]
    fn test_usage_group_reexport_covers_both_names() {
        let folder_mod: syn::File = syn::parse_str("pub use host::{Alpha, Beta};").unwrap();
        let missing = missing_reexports(&folder_mod, &["Alpha".to_string(), "Beta".to_string()]);
        assert_eq!(missing, Vec::<String>::new());
    }

    #[test]
    fn test_usage_crate_visible_reexport_does_not_count() {
        let folder_mod: syn::File = syn::parse_str("pub(crate) use host::Alpha;").unwrap();
        let missing = missing_reexports(&folder_mod, &["Alpha".to_string()]);
        assert_eq!(missing, vec![String::from("Alpha")]);
    }
}
