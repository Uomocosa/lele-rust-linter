pub fn use_name(path: &syn::Path) -> Option<String> {
    if path
        .segments
        .first()
        .is_some_and(|segment| segment.ident == "Self")
    {
        return None;
    }
    let last = path.segments.last()?;
    let name = last.ident.to_string();
    if name
        .chars()
        .next()
        .is_some_and(|first| first.is_uppercase())
    {
        Some(name)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::use_name;

    #[test]
    fn test_usage() {
        let path: syn::Path = syn::parse_str("Companion").unwrap();
        assert_eq!(use_name(&path), Some(String::from("Companion")));
    }

    #[test]
    fn test_usage_qualified_path_keeps_last_segment() {
        let path: syn::Path = syn::parse_str("crate::domain::Companion").unwrap();
        assert_eq!(use_name(&path), Some(String::from("Companion")));
    }

    #[test]
    fn test_usage_lowercase_path_is_no_type() {
        let path: syn::Path = syn::parse_str("vec").unwrap();
        assert_eq!(use_name(&path), None);
    }

    #[test]
    fn test_usage_self_path_is_no_type() {
        let path: syn::Path = syn::parse_str("Self").unwrap();
        assert_eq!(use_name(&path), None);
    }
}
