use crate::TypeUseVisitor;

pub fn record_use_tree(visitor: &mut TypeUseVisitor<'_>, tree: &syn::UseTree) {
    fn recursion(
        tree: &syn::UseTree,
        visitor: &mut TypeUseVisitor<'_>,
        record_name: &impl Fn(&syn::Ident, &mut TypeUseVisitor<'_>),
    ) {
        match tree {
            syn::UseTree::Path(path) => {
                record_name(&path.ident, visitor);
                recursion(&path.tree, visitor, record_name);
            }
            syn::UseTree::Name(name) => record_name(&name.ident, visitor),
            syn::UseTree::Rename(rename) => record_name(&rename.ident, visitor),
            syn::UseTree::Glob(_) => {}
            syn::UseTree::Group(group) => {
                for item in &group.items {
                    recursion(item, visitor, record_name);
                }
            }
        }
    }
    let record_name = |ident: &syn::Ident, visitor: &mut TypeUseVisitor<'_>| {
        let name = ident.to_string();
        if name
            .chars()
            .next()
            .is_some_and(|first| first.is_uppercase())
        {
            visitor.record(&name);
        }
    };
    recursion(tree, visitor, &record_name);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::TypeUseVisitor;

    #[test]
    fn test_usage() {
        let item: syn::ItemUse =
            syn::parse_str("pub use crate::terms::{Orphan, Host as Main};").unwrap();
        let mut users_of = BTreeMap::new();
        let mut non_type_users_of = BTreeMap::new();
        let mut visitor = TypeUseVisitor {
            users_of: &mut users_of,
            non_type_users_of: &mut non_type_users_of,
            enclosing: None,
            context: String::from("reexport.rs"),
            is_inside_use_item: false,
            count_use_items: false,
        };
        visitor.record_use_tree(&item.tree);
        assert!(visitor.non_type_users_of["Orphan"].contains("reexport.rs"));
        assert!(visitor.non_type_users_of["Host"].contains("reexport.rs"));
        assert!(!visitor.non_type_users_of.contains_key("Main"));
    }
}
