use std::path::Path;
use std::path::PathBuf;

use atomic_delegate_macros::atomic_delegates;

use crate::traits::Rule;
use crate::ConfigReportRow;
use crate::Error;
use crate::Project;
use crate::RelaxedRule;
use crate::RuleAlias;
use crate::RuleSnapshot;
use crate::RULE_ALIASES;

pub struct ConfigSync;

#[atomic_delegates]
impl ConfigSync {
    pub fn config_path(explicit: Option<&Path>, project: &Project) -> PathBuf {}
    pub fn config_paths(explicit: Option<&Path>, project: &Project) -> Result<Vec<PathBuf>, Error> {
    }
    pub fn alias_note(alias: &RuleAlias) -> String {}
    pub fn alias_notes(text: &str, rules: &[Box<dyn Rule>], aliases: &[RuleAlias]) -> Vec<String> {}
    pub fn not_enabled_line(texts: &[&str], rules: &[Box<dyn Rule>]) -> String {}
    pub fn closest_rule(name: &str, namespace: &str, rules: &[Box<dyn Rule>]) -> Option<String> {}
    pub fn render_config_report(snapshot: &[RuleSnapshot], relaxed: &[RelaxedRule]) -> String {}
}

#[rustfmt::skip]
impl ConfigSync {
    pub fn check_text(text: &str, rules: &[Box<dyn Rule>]) -> Vec<String> { Self::check_text_with_aliases(text, rules, RULE_ALIASES) }
}

#[atomic_delegates]
impl ConfigSync {
    pub(crate) fn check_text_with_aliases(
        text: &str,
        rules: &[Box<dyn Rule>],
        aliases: &[RuleAlias],
    ) -> Vec<String> {
    }
    pub(crate) fn rule_comment(rule: &dyn Rule) -> String {}
    pub(crate) fn first_sentence(summary: &str, max_chars: usize) -> String {}
    pub(crate) fn normalize_path(path: &Path) -> PathBuf {}
    pub(crate) fn report_row(entry: &RuleSnapshot, relaxed: &[RelaxedRule]) -> ConfigReportRow {}
}

#[cfg(test)]
mod tests {
    use super::ConfigSync;

    #[test]
    fn test_usage() {
        let report = ConfigSync::render_config_report(&[], &[]);
        assert!(report.contains("CODE"));
        assert_ne!(
            ConfigSync::check_text("# wrong header\n", &[]),
            Vec::<String>::new()
        );
    }
}
