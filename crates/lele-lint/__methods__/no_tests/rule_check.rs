use crate::rules;
use crate::Origin;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(_self: &rules::no_tests::NoTests, project: &Project) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    if project.no_tests_folders.is_empty() {
        return violations;
    }
    for source in project.content_sources() {
        if !matches!(source.origin, Origin::Src) {
            continue;
        }
        if !project.is_in_rule_folders(&project.no_tests_folders, source.relative_path) {
            continue;
        }
        if let Some(line) = rules::no_tests::NoTests::test_attr_line(source.file) {
            violations.push(RuleViolation::from_site(
                project.absolute_path(source.origin, source.relative_path),
                line,
                0,
                rules::no_tests::NoTests::CODE,
                "test found under a `no_tests` folder — delete the `#[cfg(test)]` block or `#[test]` and cover the behaviour where the type is used"
                    .to_string(),
            ));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::rule_check;
    use crate::rules;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = testing::parsed_project(
            Project {
                no_tests_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[(
                "terms/amount.rs",
                "pub struct Amount(pub u32);\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn test_usage() {}\n}\n",
            )],
        );
        let violations = rule_check(&rules::no_tests::NoTests, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("no_tests"));
    }

    #[test]
    fn test_usage_plain_file_is_clean() {
        let project = testing::parsed_project(
            Project {
                no_tests_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[("terms/amount.rs", "pub struct Amount(pub u32);\n")],
        );
        assert!(rule_check(&rules::no_tests::NoTests, &project).is_empty());
    }

    #[test]
    fn test_usage_outside_folders_is_clean() {
        let project = testing::parsed_project(
            Project {
                no_tests_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[(
                "logic/count.rs",
                "pub struct Count(pub u32);\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn test_usage() {}\n}\n",
            )],
        );
        assert!(rule_check(&rules::no_tests::NoTests, &project).is_empty());
    }

    #[test]
    fn test_usage_without_folders_is_clean() {
        let project = testing::parsed_project(
            Project::default(),
            &[(
                "terms/amount.rs",
                "pub struct Amount(pub u32);\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn test_usage() {}\n}\n",
            )],
        );
        assert!(rule_check(&rules::no_tests::NoTests, &project).is_empty());
    }
}
