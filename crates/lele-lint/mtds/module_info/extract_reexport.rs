use crate::Reexport;

pub fn extract_reexport(tree: &syn::UseTree) -> Vec<Reexport> {
    match tree {
        syn::UseTree::Path(p) => {
            let prefix = p.ident.to_string();
            extract_reexport(&p.tree)
                .into_iter()
                .map(|mut child| {
                    child.segments.insert(0, prefix.clone());
                    child
                })
                .collect()
        }
        syn::UseTree::Name(n) => vec![Reexport {
            segments: vec![n.ident.to_string()],
            is_glob: false,
        }],
        syn::UseTree::Glob(_) => vec![Reexport {
            segments: Vec::new(),
            is_glob: true,
        }],
        syn::UseTree::Rename(r) => vec![Reexport {
            segments: vec![r.ident.to_string()],
            is_glob: false,
        }],
        syn::UseTree::Group(g) => g.items.iter().flat_map(extract_reexport).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::extract_reexport;

    #[test]
    fn test_usage() {
        let named: syn::UseTree = syn::parse_str("player::Player").unwrap();
        let reexport = &extract_reexport(&named)[0];
        assert_eq!(reexport.segments, vec!["player", "Player"]);
        assert!(!reexport.is_glob);
        let glob: syn::UseTree = syn::parse_str("player::*").unwrap();
        assert!(extract_reexport(&glob)[0].is_glob);
    }

    #[test]
    fn test_usage_flat_group_yields_two_leaves() {
        let grouped: syn::UseTree = syn::parse_str("a::{b, c}").unwrap();
        let leaves = extract_reexport(&grouped);
        assert_eq!(leaves.len(), 2);
        assert_eq!(leaves[0].segments, vec!["a", "b"]);
        assert_eq!(leaves[1].segments, vec!["a", "c"]);
    }

    #[test]
    fn test_usage_nested_group_keeps_full_paths() {
        let grouped: syn::UseTree = syn::parse_str("a::{b::{c, d}, e}").unwrap();
        let leaves = extract_reexport(&grouped);
        let paths: Vec<Vec<String>> = leaves.iter().map(|leaf| leaf.segments.clone()).collect();
        assert_eq!(
            paths,
            vec![
                vec![String::from("a"), String::from("b"), String::from("c")],
                vec![String::from("a"), String::from("b"), String::from("d")],
                vec![String::from("a"), String::from("e")],
            ]
        );
    }
}
