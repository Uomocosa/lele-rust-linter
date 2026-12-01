use std::collections::BTreeMap;
use std::collections::BTreeSet;

use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use syn::visit::Visit;

use crate::ItemMarker;

pub(crate) struct TypeUseVisitor<'a> {
    pub(crate) users_of: &'a mut BTreeMap<String, BTreeSet<String>>,
    pub(crate) non_type_users_of: &'a mut BTreeMap<String, BTreeSet<String>>,
    pub(crate) enclosing: Option<String>,
    pub(crate) context: String,
    pub(crate) is_inside_use_item: bool,
    pub(crate) count_use_items: bool,
}

impl<'ast> Visit<'ast> for TypeUseVisitor<'_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        for name in Self::use_names(path) {
            self.record(&name);
        }
        syn::visit::visit_path(self, path);
    }
    #[atomic_delegate(TypeUseVisitor, Visit)]
    fn visit_item_use(&mut self, _item: &'ast syn::ItemUse) {}
    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        if !attr.path().is_ident("derive") {
            syn::visit::visit_attribute(self, attr);
        }
    }
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        for name in Self::use_names(&node.path) {
            self.record(&name);
        }
    }
    fn visit_item_mod(&mut self, item: &'ast syn::ItemMod) {
        let is_test = item.attrs.iter().any(|attr| ItemMarker(attr).is_cfg_test());
        if !is_test {
            syn::visit::visit_item_mod(self, item);
        }
    }
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        let is_cfg = item.attrs.iter().any(|attr| ItemMarker(attr).is_cfg_test());
        let is_test = item.attrs.iter().any(|attr| ItemMarker(attr).is_test());
        if !(is_cfg || is_test) {
            syn::visit::visit_item_fn(self, item);
        }
    }
}

#[atomic_delegates]
impl TypeUseVisitor<'_> {
    pub(crate) fn record(&mut self, name: &str) {}
    pub(crate) fn record_use_tree(&mut self, tree: &syn::UseTree) {}
    pub(crate) fn use_names(path: &syn::Path) -> Vec<String> {}
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use syn::visit::Visit;

    use crate::testing;
    use crate::TypeUseVisitor;

    #[test]
    fn test_usage() {
        let file: syn::File = syn::parse_str("pub struct Host { companion: Companion }").unwrap();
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
        visitor.visit_file(&file);
        assert_eq!(visitor.users_of.len(), 1);
        assert!(visitor.users_of["Companion"].contains("Host"));
        assert!(visitor.non_type_users_of.is_empty());
    }

    #[test]
    fn test_usage_imports_and_derives_are_not_uses() {
        let (users, _) = testing::type_use_maps(
            "use crate::domain::Companion; #[derive(Debug, Clone)] pub struct Host { companion: Companion }",
            Some("Host"),
        );
        assert_eq!(users.len(), 1);
        assert!(users["Companion"].contains("Host"));
    }

    #[test]
    fn test_usage_capitalized_segments_are_recorded() {
        let (users, _) =
            testing::type_use_maps("pub struct Host { items: Vec<Companion> }", Some("Host"));
        assert!(users.contains_key("Companion"));
        assert!(users.contains_key("Vec"));
    }

    #[test]
    fn test_usage_qualified_paths_record_every_type_segment() {
        let (users, _) = testing::type_use_maps(
            "pub struct Host { layered: effects::Layered::ModifyPT }\nimpl Host { pub fn kinds() -> Attack { Attack::restrictions() } }",
            Some("Host"),
        );
        assert!(users["Layered"].contains("Host"), "{users:?}");
        assert!(users["Attack"].contains("Host"), "{users:?}");
    }

    #[test]
    fn test_usage_self_paths_are_skipped() {
        let (users, _) = testing::type_use_maps(
            "pub struct Host; impl Host { pub fn make() -> Self { Self } }",
            Some("Host"),
        );
        assert!(users.is_empty());
    }

    #[test]
    fn test_usage_cfg_test_mod_is_not_a_type_use() {
        let (users, non_type) = testing::type_use_maps(
            "pub struct Host; #[cfg(test)] mod tests { use super::Companion; }",
            Some("Host"),
        );
        assert!(users.is_empty());
        assert!(non_type.is_empty());
    }

    #[test]
    fn test_usage_free_fn_body_is_a_non_type_use() {
        let (users, non_type) =
            testing::type_use_maps("pub fn helper() -> Companion { todo!() }", None);
        assert!(users.is_empty());
        assert!(non_type["Companion"].contains("test.rs"));
    }
}
