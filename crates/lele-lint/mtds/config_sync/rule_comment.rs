use crate::traits::Rule;
use crate::ConfigSync;

pub fn rule_comment(rule: &dyn Rule) -> String {
    let head = format!("# {} · ", rule.code());
    let max_summary = 119usize.saturating_sub(head.chars().count()).min(100);
    format!(
        "{head}{}",
        ConfigSync::first_sentence(rule.doc().summary, max_summary)
    )
}

#[cfg(test)]
mod tests {
    use super::rule_comment;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let rule = linter
            .rules
            .iter()
            .find(|rule| rule.name() == "domain_import")
            .unwrap();
        let expected = rule_comment(rule.as_ref());
        assert!(expected.starts_with("# LELE016 · "));
        assert!(expected.chars().count() <= 120);
    }
}
