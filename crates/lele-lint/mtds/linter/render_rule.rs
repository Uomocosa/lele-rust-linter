use crate::traits::Rule;
use crate::Linter;
use std::fmt::Write;

pub fn render_rule(linter: &Linter, rule: &dyn Rule) -> String {
    let doc = rule.doc();
    let mut out = String::new();
    let _ = writeln!(out, "### {} `{}`\n", rule.code(), rule.name());
    let _ = writeln!(out, "{}\n", doc.summary);
    let _ = writeln!(out, "**Why:** {}\n", doc.why);
    let _ = writeln!(out, "**Fix:** {}\n", doc.fix);
    let required: Vec<String> = rule
        .requires()
        .iter()
        .map(|code| {
            linter
                .rules
                .iter()
                .find(|candidate| candidate.code() == *code)
                .map_or_else(
                    || (*code).to_string(),
                    |candidate| format!("{} ({})", candidate.code(), candidate.name()),
                )
        })
        .collect();
    if !required.is_empty() {
        let _ = writeln!(out, "**Requires:** {}\n", required.join("; "));
    }
    let related: Vec<String> = rule
        .relations()
        .iter()
        .map(|relation| format!("`{}` ({})", relation.defers_to, relation.context))
        .collect();
    if !related.is_empty() {
        let _ = writeln!(out, "**Defers to:** {}\n", related.join("; "));
    }
    let _ = writeln!(out, "**Bad** (reports {}):\n", rule.code());
    out.push_str(&Linter::render_files(doc.bad));
    let _ = writeln!(out, "**Good:**\n");
    out.push_str(&Linter::render_files(doc.good));
    out
}

#[cfg(test)]
mod tests {
    use super::render_rule;
    use crate::testing::StubRule;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let text = render_rule(&linter, linter.rules[0].as_ref());
        assert!(text.starts_with(&format!("### {}", linter.rules[0].code())));
        assert!(text.contains("**Bad**"));
        assert!(text.contains("```rust"));
    }

    #[test]
    fn shows_requires_for_rules_that_have_them() {
        let mut linter = Linter::default();
        linter.rules.clear();
        linter.rules.push(Box::new(StubRule {
            code: "LELE901",
            name: "required",
            requires: &[],
        }));
        linter.rules.push(Box::new(StubRule {
            code: "LELE900",
            name: "requirer",
            requires: &["LELE901"],
        }));
        let requirer = &linter.rules[1];
        let text = render_rule(&linter, requirer.as_ref());
        assert!(text.contains("**Requires:** LELE901 (required)"));
        let text = render_rule(&linter, linter.rules[0].as_ref());
        assert!(!text.contains("**Requires:**"));
    }
}
