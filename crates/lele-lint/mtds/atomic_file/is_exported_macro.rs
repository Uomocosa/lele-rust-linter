use crate::Visibility;

pub fn is_exported_macro(mac: &syn::ItemMacro, file: &syn::File) -> bool {
    let Some(name) = mac.ident.as_ref().map(|ident| ident.to_string()) else {
        return false;
    };
    if mac
        .attrs
        .iter()
        .any(|attr| attr.path().is_ident("macro_export"))
    {
        return true;
    }
    file.items.iter().any(|item| {
        let syn::Item::Use(item_use) = item else {
            return false;
        };
        if !Visibility(&item_use.vis).is_exposed() {
            return false;
        }
        let mut tree = &item_use.tree;
        while let syn::UseTree::Path(path) = tree {
            tree = &path.tree;
        }
        match tree {
            syn::UseTree::Name(use_name) => use_name.ident == name,
            syn::UseTree::Rename(rename) => rename.ident == name || rename.rename == name,
            _ => false,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::is_exported_macro;

    #[test]
    fn test_usage() {
        let reexported: syn::File = syn::parse_str(
            "macro_rules! assert_datalog { () => {} }\npub(crate) use assert_datalog;\n",
        )
        .unwrap();
        let syn::Item::Macro(mac) = &reexported.items[0] else {
            panic!("expected a macro");
        };
        assert!(is_exported_macro(mac, &reexported));

        let exported: syn::File =
            syn::parse_str("#[macro_export]\nmacro_rules! check { () => {} }\n").unwrap();
        let syn::Item::Macro(mac) = &exported.items[0] else {
            panic!("expected a macro");
        };
        assert!(is_exported_macro(mac, &exported));

        let private: syn::File =
            syn::parse_str("macro_rules! check { () => {} }\nuse check;\n").unwrap();
        let syn::Item::Macro(mac) = &private.items[0] else {
            panic!("expected a macro");
        };
        assert!(!is_exported_macro(mac, &private));
    }
}
