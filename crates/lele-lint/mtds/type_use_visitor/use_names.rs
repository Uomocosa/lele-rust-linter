pub fn use_names(path: &syn::Path) -> Vec<String> {
    if path
        .segments
        .first()
        .is_some_and(|segment| segment.ident == "Self")
    {
        return Vec::new();
    }
    path.segments
        .iter()
        .filter_map(|segment| {
            let name = segment.ident.to_string();
            name.chars()
                .next()
                .is_some_and(|first| first.is_uppercase())
                .then_some(name)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::use_names;

    #[test]
    fn test_usage() {
        let path: syn::Path = syn::parse_str("Companion").unwrap();
        assert_eq!(use_names(&path), vec![String::from("Companion")]);
    }

    #[test]
    fn test_usage_qualified_path_keeps_capitalized_segments() {
        let path: syn::Path = syn::parse_str("effects::Layered::ModifyPT").unwrap();
        assert_eq!(
            use_names(&path),
            vec![String::from("Layered"), String::from("ModifyPT")]
        );
    }

    #[test]
    fn test_usage_associated_function_records_type_segment() {
        let path: syn::Path = syn::parse_str("Attack::restrictions").unwrap();
        assert_eq!(use_names(&path), vec![String::from("Attack")]);
    }

    #[test]
    fn test_usage_lowercase_path_is_no_type() {
        let path: syn::Path = syn::parse_str("vec").unwrap();
        assert_eq!(use_names(&path), Vec::<String>::new());
    }

    #[test]
    fn test_usage_self_path_is_no_type() {
        let path: syn::Path = syn::parse_str("Self::Variant").unwrap();
        assert_eq!(use_names(&path), Vec::<String>::new());
    }
}
