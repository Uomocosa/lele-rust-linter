use crate::rules;
use crate::Project;

pub fn is_foreign_self_path(type_path: Option<&[String]>, project: &Project) -> bool {
    let Some(segments) = type_path else {
        return false;
    };
    let Some((first, _)) = segments.split_first() else {
        return false;
    };
    if segments.len() <= 1 || matches!(first.as_str(), "crate" | "self" | "super" | "Self") {
        return false;
    }
    if rules::trait_impl_co_location::TraitImplCoLocation::local_module_names(project)
        .contains(first)
    {
        return false;
    }
    rules::trait_impl_co_location::TraitImplCoLocation::external_crate_names(project)
        .contains(first)
}

#[cfg(test)]
mod tests {
    use super::is_foreign_self_path;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[dependencies]\nfrogmyr = '1.0'\n",
        )
        .unwrap();
        let project = testing::parsed_project(
            Project {
                root: dir.path().to_path_buf(),
                ..testing::relative_project()
            },
            &[("rules/value.rs", "pub struct Value;")],
        );

        let dependency = vec!["frogmyr".to_string(), "Value".to_string()];
        assert!(is_foreign_self_path(Some(&dependency), &project));

        let local_module = vec!["rules".to_string(), "Value".to_string()];
        assert!(!is_foreign_self_path(Some(&local_module), &project));

        let unknown = vec!["unknown".to_string(), "Value".to_string()];
        assert!(!is_foreign_self_path(Some(&unknown), &project));

        let rooted = vec![
            "crate".to_string(),
            "stock".to_string(),
            "Value".to_string(),
        ];
        assert!(!is_foreign_self_path(Some(&rooted), &project));
        assert!(!is_foreign_self_path(
            Some(&["Value".to_string()]),
            &project
        ));
        assert!(!is_foreign_self_path(None, &project));
    }
}
