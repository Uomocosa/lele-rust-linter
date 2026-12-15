use std::collections::HashSet;

use crate::config_format;
use crate::traits::Rule;
use crate::ConfigSync;
use crate::RuleAlias;
use crate::RuleTable;

pub fn check_text_with_aliases(
    text: &str,
    rules: &[Box<dyn Rule>],
    aliases: &[RuleAlias],
) -> Vec<String> {
    let mut problems = Vec::new();
    let mut listed: HashSet<&str> = HashSet::new();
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
    let typed: toml::Value = match toml::from_str(body) {
        Ok(value) => value,
        Err(error) => {
            problems.push(format!("could not be parsed: {error}"));
            return problems;
        }
    };
    if typed
        .as_table()
        .is_some_and(|table| table.contains_key("lele"))
    {
        problems.push(String::from(
            "`[lele]` is the legacy config shape; use a workspace or crate-shaped config",
        ));
    }
    if typed
        .get("package")
        .and_then(toml::Value::as_table)
        .is_some_and(|package| package.contains_key("inherit_all"))
    {
        problems.push(String::from(
            "`package.inherit_all`: remove `inherit_all`: rules are opt-in, list each rule's table",
        ));
    }
    for (prefix, nested) in [("rules", false), ("workspace.rules", true)] {
        let root_name = prefix.split('.').next().unwrap_or(prefix);
        let section = if nested {
            typed.get(root_name).and_then(|root| root.get("rules"))
        } else {
            typed.get(root_name)
        };
        let Some(section) = section.and_then(toml::Value::as_table) else {
            continue;
        };
        for (namespace, namespace_value) in section {
            let Some(tables) = namespace_value.as_table() else {
                continue;
            };
            if !rules.iter().any(|rule| rule.namespace() == namespace) {
                continue;
            }
            for (name, value) in tables {
                let Some(table) = value.as_table() else {
                    continue;
                };
                let alias = aliases
                    .iter()
                    .find(|alias| alias.namespace == namespace && alias.old == name);
                if alias.is_some_and(|alias| alias.new.is_none()) {
                    continue;
                }
                let effective_name = alias.and_then(|alias| alias.new).unwrap_or(name.as_str());
                let Some(rule) = rules
                    .iter()
                    .find(|rule| rule.namespace() == namespace && rule.name() == effective_name)
                else {
                    if alias.is_some() {
                        continue;
                    }
                    let fix = ConfigSync::closest_rule(name, namespace, rules).map_or_else(
                        || String::from("remove the table"),
                        |known| format!("rename it to `{known}`"),
                    );
                    problems.push(format!(
                        "`{prefix}.{namespace}.{name}` is not a known rule; {fix}"
                    ));
                    continue;
                };
                listed.insert(rule.code());
                if let Err(error) = toml::Value::Table(table.clone()).try_into::<RuleTable>() {
                    problems.push(format!(
                        "`{prefix}.{namespace}.{name}` has an invalid setting: {error}"
                    ));
                }
                if let Some(exemptions) = table.get("exempt").and_then(toml::Value::as_array) {
                    for (index, exemption) in exemptions.iter().enumerate() {
                        let has_reason = exemption
                            .get("reason")
                            .and_then(toml::Value::as_str)
                            .is_some_and(|reason| !reason.trim().is_empty());
                        if !has_reason {
                            problems.push(format!(
                                "`{prefix}.{namespace}.{name}.exempt[{index}]` has no non-empty `reason`; add one"
                            ));
                        }
                    }
                }
            }
        }
        for rule in rules {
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
    for rule in rules {
        if !listed.contains(rule.code()) {
            continue;
        }
        for required in rule.requires() {
            if listed.contains(required) {
                continue;
            }
            let target = rules
                .iter()
                .find(|candidate| candidate.code() == *required)
                .map_or_else(
                    || (*required).to_string(),
                    |candidate| format!("{} ({})", candidate.code(), candidate.name()),
                );
            problems.push(format!(
                "`{} {}` has an unlisted requirement; add a table for {}, required by {} ({})",
                rule.code(),
                rule.name(),
                target,
                rule.code(),
                rule.name()
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::check_text_with_aliases;
    use crate::config_format;
    use crate::testing::rule_named;
    use crate::testing::StubRule;
    use crate::traits::Rule;
    use crate::ConfigSync;
    use crate::Linter;
    use crate::RuleAlias;
    use crate::RULE_ALIASES;

    #[test]
    fn test_usage() {
        use std::fmt::Write as _;

        let linter = Linter::default();
        let mut text = String::from(config_format::HEADER);
        for name in ["mtds", "domain_import"] {
            let comment = ConfigSync::rule_comment(rule_named(&linter, name));
            let _ = write!(text, "\n{comment}\n[rules.lint.{name}]\nlevel = \"deny\"\n");
        }
        assert_eq!(
            check_text_with_aliases(&text, &linter.rules, RULE_ALIASES),
            Vec::<String>::new()
        );
    }

    #[test]
    fn missing_header_is_reported_with_the_expected_text() {
        let linter = Linter::default();
        let problems = check_text_with_aliases("[package]\n", &linter.rules, RULE_ALIASES);
        assert!(problems
            .iter()
            .any(|problem| problem.contains("stale header")));
        assert!(problems
            .iter()
            .any(|problem| problem.contains(config_format::HEADER.trim_end())));
    }

    #[test]
    fn legacy_lele_table_is_reported() {
        let linter = Linter::default();
        let text = format!(
            "{}[lele.rules.lint.domain_import]\nlevel = \"deny\"\n",
            config_format::HEADER
        );
        let problems = check_text_with_aliases(&text, &linter.rules, RULE_ALIASES);
        assert!(
            problems
                .iter()
                .any(|problem| problem.contains("`[lele]` is the legacy config shape")),
            "{problems:?}"
        );
    }

    #[test]
    fn missing_and_stale_comment_lines_are_reported() {
        let linter = Linter::default();
        let rule = rule_named(&linter, "domain_import");
        let comment = ConfigSync::rule_comment(rule);
        let missing = format!(
            "{}[rules.lint.domain_import]\nlevel = \"deny\"\n",
            config_format::HEADER
        );
        let problems = check_text_with_aliases(&missing, &linter.rules, RULE_ALIASES);
        assert!(problems.iter().any(|problem| problem.contains(&comment)));
        let stale = format!(
            "{}# LELE016 old words\n[rules.lint.domain_import]\nlevel = \"deny\"\n",
            config_format::HEADER
        );
        assert!(check_text_with_aliases(&stale, &linter.rules, RULE_ALIASES)
            .iter()
            .any(|problem| problem.contains(&comment)));
    }

    #[test]
    fn unknown_rule_table_names_the_closest_known_rule() {
        let linter = Linter::default();
        let problems = check_text_with_aliases(
            &format!("{}[rules.lint.doc]\n", config_format::HEADER),
            &linter.rules,
            RULE_ALIASES,
        );
        assert!(problems
            .iter()
            .any(|problem| problem.contains("not a known rule") && problem.contains("docs")));
    }

    #[test]
    fn invalid_level_and_unknown_field_are_reported() {
        let linter = Linter::default();
        let rule = rule_named(&linter, "domain_import");
        let comment = ConfigSync::rule_comment(rule);
        let invalid_level = format!(
            "{header}{comment}\n[rules.lint.domain_import]\nlevel = \"sometimes\"\n",
            header = config_format::HEADER
        );
        let problems = check_text_with_aliases(&invalid_level, &linter.rules, RULE_ALIASES);
        assert!(problems
            .iter()
            .any(|problem| problem.contains("invalid setting") && problem.contains("level")));
        let unknown_field = format!(
            "{header}{comment}\n[rules.lint.domain_import]\nmood = \"deny\"\n",
            header = config_format::HEADER
        );
        let problems = check_text_with_aliases(&unknown_field, &linter.rules, RULE_ALIASES);
        assert!(problems
            .iter()
            .any(|problem| problem.contains("invalid setting") && problem.contains("mood")));
        let removed_field = format!(
            "{header}[package]\ninherit_all = true\n",
            header = config_format::HEADER
        );
        let problems = check_text_with_aliases(&removed_field, &linter.rules, RULE_ALIASES);
        assert!(problems.iter().any(|problem| problem
            .contains("remove `inherit_all`: rules are opt-in, list each rule's table")));
    }

    #[test]
    fn exemption_without_reason_is_reported() {
        let linter = Linter::default();
        let rule = rule_named(&linter, "domain_import");
        let comment = ConfigSync::rule_comment(rule);
        let text = format!(
            "{header}{comment}\n[rules.lint.domain_import]\n\
             [[rules.lint.domain_import.exempt]]\npath = \"src/legacy\"\n",
            header = config_format::HEADER
        );
        let problems = check_text_with_aliases(&text, &linter.rules, RULE_ALIASES);
        assert!(problems
            .iter()
            .any(|problem| problem.contains("reason") && problem.contains("exempt")));
    }

    #[test]
    fn unlisted_requirement_is_reported_with_its_fix() {
        let rules: Vec<Box<dyn Rule>> = vec![
            Box::new(StubRule {
                code: "LELE901",
                name: "required",
                requires: &[],
            }),
            Box::new(StubRule {
                code: "LELE900",
                name: "requirer",
                requires: &["LELE901"],
            }),
        ];
        let base_comment = ConfigSync::rule_comment(rules[0].as_ref());
        let top_comment = ConfigSync::rule_comment(rules[1].as_ref());
        let fix = "add a table for LELE901 (required), required by LELE900 (requirer)";
        let without = format!(
            "{header}{top_comment}\n[rules.lint.requirer]\nlevel = \"deny\"\n",
            header = config_format::HEADER
        );
        assert!(check_text_with_aliases(&without, &rules, RULE_ALIASES)
            .iter()
            .any(|problem| problem.contains(fix)));
        let with = format!(
            "{header}{base_comment}\n[rules.lint.required]\nlevel = \"deny\"\n\
             {top_comment}\n[rules.lint.requirer]\nlevel = \"deny\"\n",
            header = config_format::HEADER
        );
        assert!(!check_text_with_aliases(&with, &rules, RULE_ALIASES)
            .iter()
            .any(|problem| problem.contains(fix)));
    }

    #[test]
    fn removed_rule_table_is_not_an_unknown_rule() {
        let linter = Linter::default();
        let text = format!(
            "{}# LELECORE003 · Removed rule.\n[rules.lint.method_file_co_location]\nworkspace = true\n",
            config_format::HEADER
        );
        let problems = check_text_with_aliases(&text, &linter.rules, RULE_ALIASES);
        assert_eq!(problems, Vec::<String>::new(), "{problems:?}");
    }

    #[test]
    fn renamed_rule_table_is_not_an_unknown_rule() {
        let aliases = [RuleAlias {
            namespace: "lint",
            old: "old_rule",
            new: Some("domain_import"),
            removed_code: None,
        }];
        let linter = Linter::default();
        let text = format!(
            "{}[rules.lint.old_rule]\nlevel = \"deny\"\n",
            config_format::HEADER
        );
        let problems = check_text_with_aliases(&text, &linter.rules, &aliases);
        assert_eq!(problems, Vec::<String>::new(), "{problems:?}");
    }
}
