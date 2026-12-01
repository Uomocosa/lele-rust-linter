use crate::TypeUseVisitor;

pub fn record(visitor: &mut TypeUseVisitor<'_>, name: &str) {
    if visitor.is_inside_use_item && !visitor.count_use_items {
        return;
    }
    if visitor.enclosing.as_deref() == Some(name) {
        return;
    }
    if let Some(user) = visitor.enclosing.clone() {
        visitor
            .users_of
            .entry(name.to_owned())
            .or_default()
            .insert(user);
    } else {
        let context = visitor.context.clone();
        visitor
            .non_type_users_of
            .entry(name.to_owned())
            .or_default()
            .insert(context);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::record;
    use crate::TypeUseVisitor;

    #[test]
    fn test_usage() {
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
        record(&mut visitor, "Companion");
        assert!(visitor.users_of["Companion"].contains("Host"));
        assert!(visitor.non_type_users_of.is_empty());
    }

    #[test]
    fn test_usage_self_edge_is_skipped() {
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
        record(&mut visitor, "Host");
        assert!(visitor.users_of.is_empty());
        assert!(visitor.non_type_users_of.is_empty());
    }

    #[test]
    fn test_usage_missing_enclosing_is_a_non_type_use() {
        let mut users_of = BTreeMap::new();
        let mut non_type_users_of = BTreeMap::new();
        let mut visitor = TypeUseVisitor {
            users_of: &mut users_of,
            non_type_users_of: &mut non_type_users_of,
            enclosing: None,
            context: String::from("host.rs"),
            is_inside_use_item: false,
            count_use_items: false,
        };
        record(&mut visitor, "Companion");
        assert!(visitor.users_of.is_empty());
        assert!(visitor.non_type_users_of["Companion"].contains("host.rs"));
    }
}
