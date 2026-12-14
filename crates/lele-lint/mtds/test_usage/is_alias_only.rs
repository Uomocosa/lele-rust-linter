use crate::rules;

pub fn is_alias_only(file: &syn::File) -> bool {
    let mut has_alias = false;
    for item in &file.items {
        match item {
            syn::Item::Use(_) => {}
            syn::Item::Type(_) => has_alias = true,
            syn::Item::Mod(_)
                if rules::test_module_items::TestModuleItems::is_test_module(item) => {}
            _ => return false,
        }
    }
    has_alias
}

#[cfg(test)]
mod tests {
    use super::is_alias_only;

    #[test]
    fn test_usage() {
        let alias_only: syn::File = syn::parse_quote! {
            use crate::p2p;
            pub type HeldTopics = p2p::Holds<u8>;
            #[cfg(test)]
            mod tests {}
        };
        assert!(is_alias_only(&alias_only));
        let with_plain_mod: syn::File = syn::parse_quote! {
            pub type HeldTopics = Vec<u8>;
            mod helper {}
        };
        assert!(!is_alias_only(&with_plain_mod));
        let without_alias: syn::File = syn::parse_quote! {
            use crate::p2p;
        };
        assert!(!is_alias_only(&without_alias));
        let with_const: syn::File = syn::parse_quote! {
            pub type HeldTopics = Vec<u8>;
            pub const LIMIT: usize = 3;
        };
        assert!(!is_alias_only(&with_const));
    }
}
