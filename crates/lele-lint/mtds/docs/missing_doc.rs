use syn::spanned::Spanned;

pub fn missing_doc(item: &syn::Item) -> Option<(usize, &'static str)> {
    let (vis, attrs, kind, line) = match item {
        syn::Item::Struct(item) => (
            &item.vis,
            &item.attrs,
            "struct",
            item.struct_token.span().start().line,
        ),
        syn::Item::Enum(item) => (
            &item.vis,
            &item.attrs,
            "enum",
            item.enum_token.span().start().line,
        ),
        syn::Item::Trait(item) => (
            &item.vis,
            &item.attrs,
            "trait",
            item.trait_token.span().start().line,
        ),
        syn::Item::Type(item) => (
            &item.vis,
            &item.attrs,
            "type alias",
            item.type_token.span().start().line,
        ),
        syn::Item::Const(item) => (
            &item.vis,
            &item.attrs,
            "const",
            item.const_token.span().start().line,
        ),
        _ => return None,
    };
    let is_exported = match vis {
        syn::Visibility::Public(_) => true,
        syn::Visibility::Restricted(restricted) => restricted.path.is_ident("crate"),
        syn::Visibility::Inherited => false,
    };
    if !is_exported {
        return None;
    }
    if attrs.iter().any(|attr| attr.path().is_ident("doc")) {
        return None;
    }
    Some((line, kind))
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let file: syn::File = syn::parse_quote! {
            #[doc = "One card per file."]
            pub struct Amount(pub u32);
            pub struct Bare(pub u32);
        };
        let missing: Vec<&str> = file
            .items
            .iter()
            .filter_map(|item| rules::docs::Docs::missing_doc(item).map(|(_, kind)| kind))
            .collect();
        assert_eq!(missing, vec!["struct"]);
    }

    #[test]
    fn test_usage_private_items_need_no_doc() {
        let file: syn::File = syn::parse_quote! {
            struct Hidden(pub u32);
        };
        for item in &file.items {
            assert!(rules::docs::Docs::missing_doc(item).is_none());
        }
    }

    #[test]
    fn test_usage_super_visibility_needs_no_doc() {
        let file: syn::File = syn::parse_quote! {
            pub(super) struct Sibling(pub u32);
        };
        for item in &file.items {
            assert!(rules::docs::Docs::missing_doc(item).is_none());
        }
    }
}
