use crate::config_format;
use crate::traits::Rule;
use crate::ConfigSync;

pub fn check_text(text: &str, rules: &[Box<dyn Rule>]) -> Vec<String> {
    let mut problems = Vec::new();
    if !text.starts_with(config_format::HEADER) {
        problems.push(format!(
            "missing or stale header; replace the header with:\n{}",
            config_format::HEADER.trim_end()
        ));
    }
    let body = text.strip_prefix(config_format::HEADER).unwrap_or(text);
    let mut doc: toml_edit::DocumentMut = match body.parse() {
        Ok(doc) => doc,
        Err(error) => {
            problems.push(format!("could not be parsed: {error}"));
            return problems;
        }
    };
    for (prefix, nested) in [
        ("rules", false),
        ("lele.rules", true),
        ("workspace.rules", true),
    ] {
        for rule in rules {
            let root_name = prefix.split('.').next().unwrap_or(prefix);
            let table = if nested {
                doc.as_table_mut()
                    .get_mut(root_name)
                    .and_then(|item| item.as_table_mut())
                    .and_then(|root| root.get_mut("rules"))
            } else {
                doc.as_table_mut().get_mut(root_name)
            }
            .and_then(|item| item.as_table_mut())
            .and_then(|rules| rules.get_mut(rule.namespace()))
            .and_then(|item| item.as_table_mut())
            .and_then(|namespace| namespace.get_mut(rule.name()))
            .and_then(|item| item.as_table_mut());
            let Some(table) = table else {
                continue;
            };
            let expected = ConfigSync::rule_comment(rule.as_ref());
            let actual = table
                .decor()
                .prefix()
                .and_then(|raw| raw.as_str())
                .and_then(|prefix| prefix.lines().rev().find(|line| !line.trim().is_empty()))
                .map(str::trim);
            if actual != Some(expected.as_str()) {
                problems.push(format!(
                    "`{prefix}.{}.{}` has a missing or stale `# CODE · summary` line; add:\n{expected}",
                    rule.namespace(),
                    rule.name()
                ));
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::check_text;
    use crate::config_format;
    use crate::Linter;

    fn rule_named<'a>(linter: &'a Linter, name: &str) -> &'a dyn crate::traits::Rule {
        linter
            .rules
            .iter()
            .find(|rule| rule.name() == name)
            .unwrap()
            .as_ref()
    }

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let rule = rule_named(&linter, "domain_import");
        let comment = crate::ConfigSync::rule_comment(rule);
        let text = format!(
            "{}[lele.project]\n\n{comment}\n[rules.lint.domain_import]\nlevel = \"deny\"\n",
            config_format::HEADER
        );
        assert_eq!(check_text(&text, &linter.rules), Vec::<String>::new());
    }

    #[test]
    fn missing_header_is_reported_with_the_expected_text() {
        let linter = Linter::default();
        let problems = check_text("[lele.project]\n", &linter.rules);
        assert!(problems
            .iter()
            .any(|problem| problem.contains("stale header")));
        assert!(problems
            .iter()
            .any(|problem| problem.contains(config_format::HEADER.trim_end())));
    }

    #[test]
    fn missing_and_stale_comment_lines_are_reported() {
        let linter = Linter::default();
        let rule = rule_named(&linter, "domain_import");
        let comment = crate::ConfigSync::rule_comment(rule);
        let missing = format!(
            "{}[rules.lint.domain_import]\nlevel = \"deny\"\n",
            config_format::HEADER
        );
        let problems = check_text(&missing, &linter.rules);
        assert!(problems.iter().any(|problem| problem.contains(&comment)));
        let stale = format!(
            "{}# LELE016 old words\n[rules.lint.domain_import]\nlevel = \"deny\"\n",
            config_format::HEADER
        );
        assert!(check_text(&stale, &linter.rules)
            .iter()
            .any(|problem| problem.contains(&comment)));
    }
}
