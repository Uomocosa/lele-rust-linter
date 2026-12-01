use std::collections::BTreeMap;
use std::collections::BTreeSet;

use syn::visit::Visit;

use crate::TypeUseVisitor;

pub(crate) fn type_use_maps(
    source: &str,
    enclosing: Option<&str>,
) -> (
    BTreeMap<String, BTreeSet<String>>,
    BTreeMap<String, BTreeSet<String>>,
) {
    let file: syn::File = syn::parse_str(source).unwrap();
    let mut users_of = BTreeMap::new();
    let mut non_type_users_of = BTreeMap::new();
    let mut visitor = TypeUseVisitor {
        users_of: &mut users_of,
        non_type_users_of: &mut non_type_users_of,
        enclosing: enclosing.map(str::to_owned),
        context: String::from("test.rs"),
        is_inside_use_item: false,
        count_use_items: false,
    };
    visitor.visit_file(&file);
    (users_of, non_type_users_of)
}

#[cfg(test)]
mod tests {
    use super::type_use_maps;

    #[test]
    fn test_usage() {
        let (users, non_type) =
            type_use_maps("pub struct Host { companion: Companion }", Some("Host"));
        assert!(users["Companion"].contains("Host"));
        assert!(non_type.is_empty());
    }

    #[test]
    fn test_usage_missing_enclosing_records_a_non_type_use() {
        let (users, non_type) = type_use_maps("pub fn helper() -> Companion { todo!() }", None);
        assert!(users.is_empty());
        assert!(non_type["Companion"].contains("test.rs"));
    }
}
