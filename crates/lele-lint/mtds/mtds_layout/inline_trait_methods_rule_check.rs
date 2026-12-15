use crate::rules;
use crate::ItemMarker;
use crate::Project;
use crate::RuleViolation;

pub fn inline_trait_methods_rule_check(
    _self: &rules::mtds_layout::MtdsLayout,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = rules::mtds_layout::MtdsLayout::config_violations(project);
    for (rel_path, file) in &project.parsed_files {
        for item in &file.items {
            let syn::Item::Impl(impl_block) = item else {
                continue;
            };
            if impl_block
                .attrs
                .iter()
                .any(|attr| ItemMarker(attr).is_cfg_test())
            {
                continue;
            }
            violations.extend(rules::mtds_layout::MtdsLayout::impl_block_violations(
                project, rel_path, file, impl_block,
            ));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::inline_trait_methods_rule_check;
    use crate::rules;
    use crate::Project;

    #[test]
    fn test_usage() {
        let project = Project::default();
        assert!(
            inline_trait_methods_rule_check(&rules::mtds_layout::MtdsLayout, &project).is_empty()
        );
    }
}
