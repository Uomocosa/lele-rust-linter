use std::collections::BTreeSet;

use crate::Linter;

pub fn validate_requires(linter: &Linter) -> Vec<String> {
    let codes: BTreeSet<&str> = linter.rules.iter().map(|rule| rule.code()).collect();
    let mut problems = Vec::new();
    for rule in &linter.rules {
        for required in rule.requires() {
            if !codes.contains(required) {
                problems.push(format!(
                    "{} ({}) requires unknown rule `{required}`",
                    rule.code(),
                    rule.name()
                ));
                continue;
            }
            let mut reachable = BTreeSet::new();
            let mut stack = vec![*required];
            while let Some(code) = stack.pop() {
                if !reachable.insert(code) {
                    continue;
                }
                if let Some(current) = linter
                    .rules
                    .iter()
                    .find(|candidate| candidate.code() == code)
                {
                    for dependency in current.requires() {
                        if codes.contains(dependency) {
                            stack.push(*dependency);
                        }
                    }
                }
            }
            if reachable.contains(rule.code()) {
                problems.push(format!(
                    "requires cycle: {} -> {} -> ... -> {}",
                    rule.code(),
                    required,
                    rule.code()
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::validate_requires;
    use crate::testing::StubRule;
    use crate::Linter;

    #[test]
    fn test_usage() {
        assert_eq!(validate_requires(&Linter::default()), Vec::<String>::new());
    }

    #[test]
    fn detects_unknown_rules_and_cycles() {
        let mut linter = Linter::default();
        linter.rules.clear();
        linter.rules.push(Box::new(StubRule {
            code: "LELE001",
            name: "first",
            requires: &["LELE002", "LELE999"],
        }));
        linter.rules.push(Box::new(StubRule {
            code: "LELE002",
            name: "second",
            requires: &["LELE001"],
        }));
        let problems = validate_requires(&linter);
        assert!(problems
            .iter()
            .any(|problem| problem.contains("unknown rule `LELE999`")));
        assert!(problems
            .iter()
            .any(|problem| problem.contains("requires cycle")));
    }
}
