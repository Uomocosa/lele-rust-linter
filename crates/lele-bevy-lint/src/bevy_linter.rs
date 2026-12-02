use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use derive_more::DerefMut;
use lele_lint::ErrorFormat;
use lele_lint::Linter;
use lele_lint::traits::Rule;

#[derive(Deref, DerefMut)]
pub struct BevyLinter(pub Linter);

impl Default for BevyLinter {
    #[atomic_delegate(BevyLinter)]
    fn default() -> Self {}
}

#[atomic_delegates]
impl From<ErrorFormat> for BevyLinter {
    fn from(error_format: ErrorFormat) -> Self {}
}

#[atomic_delegates]
impl BevyLinter {
    pub fn bevy_rules() -> Vec<Box<dyn Rule>> {}
    pub fn skill_markdown(&self) -> String {}
}

#[cfg(test)]
mod tests {
    use super::BevyLinter;
    use lele_lint::ErrorFormat;

    #[test]
    fn test_usage() {
        let linter = BevyLinter::default();
        assert!(linter.rules.iter().any(|rule| rule.name() == "bevy_ui"));
        let markdown = BevyLinter::from(ErrorFormat::Clippy).skill_markdown();
        assert_ne!(markdown, "");
    }

    #[test]
    fn every_requirement_names_a_rule_and_the_graph_has_no_cycles() {
        let mut linter = BevyLinter::default();
        linter.extend_rules(lele_lint::Linter::default().rules);
        let problems = linter.validate_requires();
        assert_eq!(problems, Vec::<String>::new());
    }
}
