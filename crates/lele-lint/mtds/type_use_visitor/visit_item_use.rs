use crate::TypeUseVisitor;

pub fn visit_item_use(visitor: &mut TypeUseVisitor<'_>, item: &syn::ItemUse) {
    if visitor.count_use_items {
        visitor.record_use_tree(&item.tree);
    }
    visitor.is_inside_use_item = true;
    syn::visit::visit_item_use(visitor, item);
    visitor.is_inside_use_item = false;
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::visit_item_use;
    use crate::TypeUseVisitor;

    #[test]
    fn test_usage() {
        let item: syn::ItemUse = syn::parse_str("use crate::domain::Companion;").unwrap();
        let mut users_of = BTreeMap::new();
        let mut non_type_users_of = BTreeMap::new();
        let mut visitor = TypeUseVisitor {
            users_of: &mut users_of,
            non_type_users_of: &mut non_type_users_of,
            enclosing: Some(String::from("Host")),
            context: String::from("host.rs"),
            is_inside_use_item: false,
            count_use_items: false,
        };
        visit_item_use(&mut visitor, &item);
        assert!(!visitor.is_inside_use_item);
        assert!(visitor.users_of.is_empty());
        assert!(visitor.non_type_users_of.is_empty());
    }

    #[test]
    fn test_usage_glob_import_is_not_a_use() {
        let item: syn::ItemUse = syn::parse_str("use crate::domain::*;").unwrap();
        let mut users_of = BTreeMap::new();
        let mut non_type_users_of = BTreeMap::new();
        let mut visitor = TypeUseVisitor {
            users_of: &mut users_of,
            non_type_users_of: &mut non_type_users_of,
            enclosing: Some(String::from("Host")),
            context: String::from("host.rs"),
            is_inside_use_item: false,
            count_use_items: false,
        };
        visit_item_use(&mut visitor, &item);
        assert!(!visitor.is_inside_use_item);
        assert!(visitor.users_of.is_empty());
        assert!(visitor.non_type_users_of.is_empty());
    }
}
