use crate::rules;
use crate::Origin;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(_self: &rules::docs::Docs, project: &Project) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    if project.docs_folders.is_empty() {
        return violations;
    }
    for source in project.content_sources() {
        if !matches!(source.origin, Origin::Src) {
            continue;
        }
        if !project.is_in_rule_folders(&project.docs_folders, source.relative_path) {
            continue;
        }
        for item in &source.file.items {
            if let Some((line, kind)) = rules::docs::Docs::missing_doc(item) {
                violations.push(RuleViolation::from_site(
                    project.absolute_path(source.origin, source.relative_path),
                    line,
                    0,
                    rules::docs::Docs::CODE,
                    format!(
                        "public {kind} has no `///` doc comment — document what one value of it is"
                    ),
                ));
            }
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
                docs_folders: vec![std::path::PathBuf::from("src/logic")],
                ..Project::default()
            },
            &[(
                "logic/count.rs",
                "/// A counted thing.\n pub struct Count(pub u32);\n pub struct Bare(pub u32);\n",
            )],
        );
        let violations = rule_check(&rules::docs::Docs, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("no `///` doc comment"));
    }

    #[test]
    fn test_usage_documented_file_is_clean() {
        let project = testing::parsed_project(
            Project {
                docs_folders: vec![std::path::PathBuf::from("src/logic")],
                ..Project::default()
            },
            &[(
                "logic/count.rs",
                "/// A counted thing.\n pub struct Count(pub u32);\n",
            )],
        );
        assert!(rule_check(&rules::docs::Docs, &project).is_empty());
    }

    #[test]
    fn test_usage_outside_folders_is_clean() {
        let project = testing::parsed_project(
            Project {
                docs_folders: vec![std::path::PathBuf::from("src/logic")],
                ..Project::default()
            },
            &[("terms/amount.rs", "pub struct Amount(pub u32);\n")],
        );
        assert!(rule_check(&rules::docs::Docs, &project).is_empty());
    }

    #[test]
    fn test_usage_without_folders_is_clean() {
        let project = testing::parsed_project(
            Project::default(),
            &[("logic/count.rs", "pub struct Count(pub u32);\n")],
        );
        assert!(rule_check(&rules::docs::Docs, &project).is_empty());
    }
}
