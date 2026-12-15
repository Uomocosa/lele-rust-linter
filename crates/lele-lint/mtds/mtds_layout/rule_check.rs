use crate::rules;
use crate::Project;
use crate::RuleViolation;

pub fn rule_check(_self: &rules::mtds_layout::MtdsLayout, project: &Project) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    violations.extend(_self.method_visibility_rule_check(project));
    violations.extend(_self.atomic_delegates_rule_check(project));
    violations.extend(_self.methods_layout_rule_check(project));
    violations.extend(_self.delegate_macro_rule_check(project));
    violations.extend(_self.methods_are_delegates_rule_check(project));
    violations.extend(_self.inline_trait_methods_rule_check(project));
    violations
}

#[cfg(test)]
mod tests {
    use super::rule_check;
    use crate::rules;
    use crate::Project;

    #[test]
    fn test_usage() {
        assert!(rule_check(&rules::mtds_layout::MtdsLayout, &Project::default()).is_empty());
    }
}
