pub fn is_foreign_self_path(type_path: Option<&[String]>) -> bool {
    let Some(segments) = type_path else {
        return false;
    };
    let Some((first, _)) = segments.split_first() else {
        return false;
    };
    segments.len() > 1 && !matches!(first.as_str(), "crate" | "self" | "super" | "Self")
}

#[cfg(test)]
mod tests {
    use super::is_foreign_self_path;

    #[test]
    fn test_usage() {
        let foreign = vec!["frogmyr".to_string(), "Value".to_string()];
        assert!(is_foreign_self_path(Some(&foreign)));

        let rooted = vec![
            "crate".to_string(),
            "stock".to_string(),
            "Value".to_string(),
        ];
        assert!(!is_foreign_self_path(Some(&rooted)));
        assert!(!is_foreign_self_path(Some(&["Value".to_string()])));
        assert!(!is_foreign_self_path(None));
    }
}
