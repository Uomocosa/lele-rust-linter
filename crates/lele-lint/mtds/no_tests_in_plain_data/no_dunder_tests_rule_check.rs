use crate::rules;
use crate::Project;
use crate::RuleViolation;

pub fn no_dunder_tests_rule_check(
    _self: &rules::no_tests_in_plain_data::NoTestsInPlainData,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();

    for source in project.content_sources() {
        let rel_path = source.relative_path;
        let file = source.file;
        if !project.is_in_dunder_dir(rel_path) {
            continue;
        }
        for item in &file.items {
            let Some(line) = rules::no_tests_in_plain_data::NoTestsInPlainData::cfg_test_line(item)
            else {
                continue;
            };
            violations.push(RuleViolation::from_site(project.absolute_path(source.origin, rel_path), line, 0, rules::no_tests_in_plain_data::NoTestsInPlainData::CODE, "`#[cfg(test)]` is not allowed in a `__basic__` container — cover the function or method that uses these types instead"
                    .to_string()));
        }
    }

    violations
}

#[cfg(test)]
mod tests {
    use super::no_dunder_tests_rule_check;
    use crate::rules::no_tests_in_plain_data::NoTestsInPlainData;
    use crate::testing;

    #[test]
    fn test_usage() {
        let project = testing::parsed_project(
            testing::dunder_project(),
            &[(
                "discovery/__basic__/newtypes.rs",
                "#[cfg(test)] mod tests { #[test] fn test_usage() {} }",
            )],
        );
        let violations = no_dunder_tests_rule_check(&NoTestsInPlainData, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("__basic__"));
    }

    #[test]
    fn test_usage_allows_tests_outside_dunder() {
        let project = testing::parsed_project(
            testing::dunder_project(),
            &[(
                "discovery/newtypes.rs",
                "#[cfg(test)] mod tests { #[test] fn test_usage() {} }",
            )],
        );
        assert!(no_dunder_tests_rule_check(&NoTestsInPlainData, &project).is_empty());
    }

    #[test]
    fn test_usage_allows_tests_in_bevy_systems_dir() {
        let project = testing::parsed_project(
            testing::dunder_project(),
            &[(
                "discovery/__bevy_systems__/poll_input.rs",
                "#[cfg(test)] mod tests { #[test] fn test_usage() {} }",
            )],
        );
        assert!(no_dunder_tests_rule_check(&NoTestsInPlainData, &project).is_empty());
    }
}

// no test_usage necessary
