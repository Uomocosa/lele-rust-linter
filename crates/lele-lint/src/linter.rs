use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;

use crate::traits::Rule;
use crate::Config;
use crate::Error;
use crate::ErrorFormat;
use crate::ExampleFile;
use crate::PathExemption;
use crate::Project;
use crate::RelaxedRule;
use crate::RuleViolation;
use std::fmt::Write as _;
use std::io::Write;

pub struct Linter {
    pub rules: Vec<Box<dyn Rule>>,
    pub error_format: ErrorFormat,
    pub exemptions: Vec<PathExemption>,
}

impl Default for Linter {
    #[atomic_delegate(Linter)]
    fn default() -> Self {}
}

#[atomic_delegates]
impl Linter {
    pub fn run(&self, project: &Project) -> i32 {}
    pub fn rules_markdown(&self) -> String {}
    pub fn skill_markdown(&self) -> String {}
    pub fn render_rule(&self, rule: &dyn Rule) -> String {}
    pub fn print_rule_list(&self) {}
    pub fn print_violations(&self, violations: &[RuleViolation]) {}
    pub fn retain_codes(&mut self, codes: &[String]) -> Vec<String> {}
    pub fn validate_requires(&self) -> Vec<String> {}
    pub fn violations(&self, project: &Project) -> Vec<RuleViolation> {}
    pub fn apply_rule_settings(&mut self, config: &Config) -> Result<Vec<RelaxedRule>, Error> {}
    pub fn render_relaxed_banner(relaxed: &[RelaxedRule]) -> String {}
    pub fn render_report(
        violations: &[RuleViolation],
        rules: &[Box<dyn Rule>],
        color: bool,
    ) -> String {
    }
    pub fn render_violation(
        violation: &RuleViolation,
        source: Option<&str>,
        rule_fix: Option<&str>,
        color: bool,
    ) -> String {
    }
    pub fn render_summary(violations: &[RuleViolation], color: bool) -> String {}
    pub fn explain(&self, code_or_name: &str) -> Option<String> {}
}

#[rustfmt::skip]
impl Linter {
    pub fn exempt(&mut self, exemption: PathExemption) { self.exemptions.push(exemption); }
    pub fn extend_rules(&mut self, rules: Vec<Box<dyn Rule>>) { self.rules.extend(rules); }
}

#[atomic_delegates]
impl Linter {
    pub(crate) fn use_color() -> bool {}
    pub(crate) fn print_github(d: &RuleViolation, w: &mut impl Write) {}
}

impl Linter {
    pub(crate) fn paint(color: bool, style: &str, text: &str) -> String {
        if color {
            format!("\x1b[{style}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }
}

impl Linter {
    pub(crate) fn render_files(files: &[ExampleFile]) -> String {
        let mut out = String::new();
        for file in files {
            let lang = if file.path.ends_with(".toml") {
                "toml"
            } else {
                "rust"
            };
            let _ = writeln!(out, "`{}`\n", file.path);
            let _ = writeln!(out, "```{lang}\n{}```\n", file.source);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let by_name = linter.explain("no_positional");
        let code = linter
            .rules
            .iter()
            .find(|rule| rule.name() == "no_positional")
            .map(|rule| rule.code().to_lowercase());
        let by_code = linter.explain(code.as_deref().unwrap_or(""));
        assert!(by_code.is_some());
        assert_eq!(by_code, by_name);
        assert!(linter.explain("LELE999").is_none());
    }

    #[test]
    fn every_requirement_names_a_rule_and_the_graph_has_no_cycles() {
        let linter = Linter::default();
        let problems = linter.validate_requires();
        assert_eq!(problems, Vec::<String>::new());
    }
}
