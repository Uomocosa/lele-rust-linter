use std::collections::BTreeSet;

use crate::common;

pub fn defined_type_names(file: common::SourceFile) -> BTreeSet<String> {
    file.items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(item) => Some(item.ident.to_string()),
            syn::Item::Enum(item) => Some(item.ident.to_string()),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::defined_type_names;
    use crate::common;

    #[test]
    fn test_usage() {
        let file: syn::File =
            syn::parse_str("pub struct Host;\npub enum HostFrom { Fast, Slow }\n").unwrap();
        assert_eq!(
            defined_type_names(common::SourceFile(&file)),
            BTreeSet::from(["Host".to_string(), "HostFrom".to_string()])
        );
    }
}
