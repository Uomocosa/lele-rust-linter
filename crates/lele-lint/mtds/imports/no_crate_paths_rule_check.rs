use syn::visit::Visit;

use crate::common;
use crate::rules;
use crate::Project;
use crate::RuleViolation;

pub fn no_crate_paths_rule_check(
    _self: &rules::imports::Imports,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();

    for source in project.content_sources() {
        let rel_path = source.relative_path;
        let file = source.file;
        if common::SourcePath(rel_path).is_crate_root() {
            continue;
        }
        let mut hits = Vec::new();
        {
            let mut visitor = rules::imports::CratePathVisitor(&mut hits);
            visitor.visit_file(file);
        }
        for hit in std::mem::take(&mut hits) {
            violations.push(RuleViolation::from_site(project.absolute_path(source.origin, rel_path), hit.line, 0, rules::imports::Imports::CODE, format!(
                    "`{}` path used outside a top-level `use` declaration — add `use crate::<module>;` at the top of the file and reference `<module>::…` instead",
                    hit.path
                )));
        }
    }

    violations
}

#[cfg(test)]
mod tests {
    use super::no_crate_paths_rule_check;
    use crate::rules;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let rule = rules::imports::Imports;
        let project = Project::default();
        assert!(no_crate_paths_rule_check(&rule, &project).is_empty());
    }

    #[test]
    fn test_usage_flags_inline_crate_path() {
        let src = r"
            use crate::boxes;
            pub fn connect(own_id: crate::boxes::PlayerId) {}
        ";
        assert_eq!(testing::crate_path_hit_lines(src), vec![3]);
    }

    #[test]
    fn test_usage_allows_top_level_use() {
        let src = "use crate::boxes;\nfn f() -> boxes::PlayerId { boxes::PlayerId::default() }\n";
        assert_eq!(testing::crate_path_hit_lines(src), Vec::<usize>::new());
    }

    #[test]
    fn test_usage_allows_pub_crate_visibility() {
        let src = "pub(crate) mod boxes;\npub(crate) use boxes::PlayerId;\n";
        assert_eq!(testing::crate_path_hit_lines(src), Vec::<usize>::new());
    }

    #[test]
    fn test_usage_allows_super_and_self() {
        let src = "use super::player;\nfn f() { super::player::Player::default(); }\n";
        assert_eq!(testing::crate_path_hit_lines(src), Vec::<usize>::new());
    }
}
