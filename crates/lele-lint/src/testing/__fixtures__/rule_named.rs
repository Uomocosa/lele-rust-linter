use crate::traits::Rule;
use crate::Linter;

pub(crate) fn rule_named<'a>(linter: &'a Linter, name: &str) -> &'a dyn Rule {
    linter
        .rules
        .iter()
        .find(|rule| rule.name() == name)
        .unwrap()
        .as_ref()
}

#[cfg(test)]
mod tests {
    use super::rule_named;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        assert_eq!(rule_named(&linter, "domain_import").code(), "LELE016");
    }
}
