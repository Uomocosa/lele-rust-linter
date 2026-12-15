use std::collections::BTreeSet;

use crate::config_format;
use crate::traits::Rule;
use crate::ConfigSync;
use crate::RuleAlias;

pub fn alias_notes(text: &str, rules: &[Box<dyn Rule>], aliases: &[RuleAlias]) -> Vec<String> {
    let body = text.strip_prefix(config_format::HEADER).unwrap_or(text);
    let Ok(value) = toml::from_str::<toml::Value>(body) else {
        return Vec::new();
    };
    let mut seen: BTreeSet<(String, String)> = BTreeSet::new();
    let mut notes = Vec::new();
    for prefix in ["rules", "workspace.rules"] {
        let root = prefix.split('.').next().unwrap_or(prefix);
        let section = if prefix == "rules" {
            value.get(root)
        } else {
            value.get(root).and_then(|root| root.get("rules"))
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
            for name in tables.keys() {
                let Some(alias) = aliases
                    .iter()
                    .find(|alias| alias.namespace == namespace && alias.old == name)
                else {
                    continue;
                };
                if seen.insert((namespace.clone(), name.clone())) {
                    notes.push(ConfigSync::alias_note(alias));
                }
            }
        }
    }
    notes
}

#[cfg(test)]
mod tests {
    use super::alias_notes;
    use crate::config_format;
    use crate::Linter;
    use crate::RuleAlias;

    #[test]
    fn test_usage() {
        let aliases = [
            RuleAlias {
                namespace: "lint",
                old: "old_rule",
                new: Some("domain_import"),
                removed_code: None,
            },
            RuleAlias {
                namespace: "lint",
                old: "method_file_co_location",
                new: None,
                removed_code: Some("LELECORE003"),
            },
            RuleAlias {
                namespace: "bevy",
                old: "old_rule",
                new: Some("bevy_ui"),
                removed_code: None,
            },
        ];
        let text = format!(
            "{header}[rules.lint.old_rule]\nlevel = \"deny\"\n\n\
             [rules.lint.method_file_co_location]\nworkspace = true\n\n\
             [workspace.rules.lint.old_rule]\nlevel = \"deny\"\n\n\
             [rules.bevy.old_rule]\nlevel = \"deny\"\n",
            header = config_format::HEADER
        );
        let linter = Linter::default();
        let notes = alias_notes(&text, &linter.rules, &aliases);
        assert_eq!(
            notes,
            vec![
                String::from("removed: method_file_co_location (LELECORE003) — delete this table"),
                String::from(
                    "renamed: old_rule -> domain_import (old name accepted until the next release)"
                ),
            ]
        );
    }
}
