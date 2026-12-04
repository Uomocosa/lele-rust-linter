use crate::rules;
use crate::Origin;
use crate::Project;
use crate::RuleViolation;
use crate::TestUsageMode;

const OPT_OUT: &str = "// no test_usage necessary";

pub fn rule_check(_self: &rules::test_usage::TestUsage, project: &Project) -> Vec<RuleViolation> {
    let mut violations = Vec::new();

    for source in project.content_sources() {
        if matches!(source.origin, Origin::Examples) {
            continue;
        }
        let rel_path = source.relative_path;
        if matches!(source.origin, Origin::Src)
            && project.is_in_rule_folders(&project.no_tests_folders, rel_path)
        {
            continue;
        }
        if rules::test_usage::TestUsage::needs_no_test_usage(
            source.origin,
            rel_path,
            source.file,
            project,
        ) {
            let absolute = project.absolute_path(source.origin, rel_path);
            if rules::test_usage::TestUsage::reads_opt_out(&absolute) {
                violations.push(RuleViolation::from_file(absolute, rules::test_usage::TestUsage::CODE, format!(
                        "file `{}` needs no `test_usage` — delete the `{OPT_OUT}` opt-out: plain-data and `__bevy_systems__/` files need no opt-out",
                        rel_path.display()
                    )));
            }
            continue;
        }
        if rules::test_usage::TestUsage::is_exempt(source.origin, rel_path, source.file, project) {
            continue;
        }
        let branching_only_skip = project.test_usage_mode == Some(TestUsageMode::BranchingOnly)
            && rules::test_usage::TestUsage::in_test_usage_folders(project, rel_path)
            && !rules::test_usage::TestUsage::file_has_branching(
                rel_path,
                source.file,
                project,
                source.origin,
            );
        if branching_only_skip {
            continue;
        }

        let absolute = project.absolute_path(source.origin, rel_path);
        if rules::test_usage::TestUsage::reads_opt_out(&absolute) {
            continue;
        }

        if !source.has_test_usage() {
            violations.push(RuleViolation::from_file(absolute, rules::test_usage::TestUsage::CODE, format!(
                    "file `{}` has no `test_usage` test — add `#[cfg(test)] mod tests {{ #[test] fn test_usage() {{ ... }} }}`, or end the file with `{OPT_OUT}` if there is nothing to test",
                    rel_path.display()
                )));
        }
    }

    violations
}

#[cfg(test)]
mod tests {
    use super::rule_check;
    use crate::rules;
    use crate::testing;
    use crate::DunderPath;
    use crate::Origin;
    use crate::ParsedSource;
    use crate::Project;
    use std::path::Path;

    #[test]
    fn test_usage() {
        let rule = rules::test_usage::TestUsage;
        let project = Project::default();
        assert!(rule_check(&rule, &project).is_empty());
    }

    #[test]
    fn test_usage_finds_test_usage() {
        let file: syn::File =
            syn::parse_str("#[cfg(test)] mod tests { #[test] fn test_usage() { assert!(true); } }")
                .unwrap();
        assert!(ParsedSource {
            origin: Origin::Src,
            relative_path: Path::new("a.rs"),
            file: &file
        }
        .has_test_usage());
    }

    #[test]
    fn test_usage_missing() {
        let file: syn::File = syn::parse_str("pub fn compute(x: u32) -> u32 { x * 2 }").unwrap();
        assert!(!ParsedSource {
            origin: Origin::Src,
            relative_path: Path::new("a.rs"),
            file: &file
        }
        .has_test_usage());
    }

    #[test]
    fn test_usage_skips_a_file_under_no_tests_folders() {
        let rule = rules::test_usage::TestUsage;
        let project = testing::parsed_project(
            Project {
                no_tests_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[(
                "terms/value.rs",
                "pub struct Value(pub u32);\n\n#[rustfmt::skip]\nimpl Value {\n    pub fn doubled(&self) -> u32 { **self * 2 }\n}\n",
            )],
        );
        assert!(rule_check(&rule, &project).is_empty());
    }

    #[test]
    fn test_usage_outside_no_tests_folders_still_needs_a_test() {
        let rule = rules::test_usage::TestUsage;
        let project = testing::parsed_project(
            Project {
                no_tests_folders: vec![std::path::PathBuf::from("src/terms")],
                ..Project::default()
            },
            &[(
                "logic/other.rs",
                "pub struct Other(pub u32);\n\n#[rustfmt::skip]\nimpl Other {\n    pub fn doubled(&self) -> u32 { **self * 2 }\n}\n",
            )],
        );
        let violations = rule_check(&rule, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("has no `test_usage`"));
    }

    #[test]
    fn test_usage_systems_file_without_tests_is_clean() {
        use std::path::PathBuf;
        let rule = rules::test_usage::TestUsage;
        let system: syn::File = syn::parse_str("pub fn tick() {}").unwrap();
        let mut project = Project {
            dunder_paths: DunderPath::defaults(),
            ..Project::default()
        };
        project
            .parsed_files
            .insert(PathBuf::from("enemy/__bevy_systems__/tick.rs"), system);
        assert!(rule_check(&rule, &project).is_empty());
    }

    #[test]
    fn test_usage_systems_file_with_opt_out_is_flagged() {
        use std::path::PathBuf;
        let rule = rules::test_usage::TestUsage;
        let dir = tempfile::tempdir().unwrap();
        let rel = Path::new("enemy/__bevy_systems__/tick.rs");
        let absolute = dir.path().join(rel);
        std::fs::create_dir_all(absolute.parent().unwrap()).unwrap();
        let source = "pub fn tick() {}\n\n// no test_usage necessary\n";
        std::fs::write(&absolute, source).unwrap();
        let mut project = Project {
            src_dir: dir.path().to_path_buf(),
            dunder_paths: DunderPath::defaults(),
            ..Project::default()
        };
        project
            .parsed_files
            .insert(PathBuf::from(rel), syn::parse_str(source).unwrap());
        let violations = rule_check(&rule, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].message.contains("need no opt-out"));
    }

    #[test]
    fn test_usage_opt_out_only_at_end() {
        assert!(!rules::test_usage::TestUsage::opt_out_at_end(
            "// no test_usage necessary\n\npub fn compute() {}\n"
        ));
        assert!(rules::test_usage::TestUsage::opt_out_at_end(
            "pub fn compute() {}\n\n// no test_usage necessary\n"
        ));
        assert!(!rules::test_usage::TestUsage::opt_out_at_end(
            "pub fn compute() {}\n"
        ));
    }
}

// no test_usage necessary
