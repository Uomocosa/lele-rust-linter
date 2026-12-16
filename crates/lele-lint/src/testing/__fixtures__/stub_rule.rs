use crate::traits::Rule;
use crate::Category;
use crate::Project;
use crate::RuleDoc;
use crate::RuleViolation;

pub(crate) struct StubRule {
    pub(crate) code: &'static str,
    pub(crate) name: &'static str,
    pub(crate) requires: &'static [&'static str],
}

impl StubRule {
    const DOC: RuleDoc = RuleDoc {
        category: Category::Delegates,
        summary: "",
        why: "",
        fix: "",
        bad: &[],
        good: &[],
    };
}

#[rustfmt::skip]
impl Rule for StubRule {
    fn name(&self) -> &'static str { self.name }
    fn code(&self) -> &'static str { self.code }
    fn doc(&self) -> RuleDoc { Self::DOC }
    fn check(&self, _project: &Project) -> Vec<RuleViolation> { Vec::new() }
    fn requires(&self) -> &'static [&'static str] { self.requires }
}

#[cfg(test)]
mod tests {
    use super::StubRule;
    use crate::traits::Rule;

    #[test]
    fn test_usage() {
        let rule = StubRule {
            code: "LELE001",
            name: "stub",
            requires: &[],
        };
        assert_eq!(rule.code(), "LELE001");
        assert_eq!(rule.name(), "stub");
        assert_eq!(rule.namespace(), "local");
    }
}
