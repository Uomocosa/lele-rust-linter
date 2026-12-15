use crate::config_format;
use crate::traits::Rule;
use crate::RULE_ALIASES;

pub fn not_enabled_line(texts: &[&str], rules: &[Box<dyn Rule>]) -> String {
    let mut missing = Vec::new();
    for rule in rules {
        let mut listed = false;
        for text in texts {
            let body = text.strip_prefix(config_format::HEADER).unwrap_or(text);
            let Ok(value) = toml::from_str::<toml::Value>(body) else {
                continue;
            };
            for prefix in ["rules", "workspace.rules"] {
                let root = prefix.split('.').next().unwrap_or(prefix);
                let section = if prefix == "rules" {
                    value.get(root)
                } else {
                    value.get(root).and_then(|root| root.get("rules"))
                };
                if section
                    .and_then(|section| section.get(rule.namespace()))
                    .and_then(|namespace| namespace.get(rule.name()))
                    .is_some()
                {
                    listed = true;
                }
                for alias in RULE_ALIASES.iter().filter(|alias| {
                    alias.namespace == rule.namespace() && alias.new == Some(rule.name())
                }) {
                    if section
                        .and_then(|section| section.get(rule.namespace()))
                        .and_then(|namespace| namespace.get(alias.old))
                        .is_some()
                    {
                        listed = true;
                    }
                }
            }
        }
        if !listed {
            missing.push(format!("{} {}", rule.code(), rule.name()));
        }
    }
    if missing.is_empty() {
        String::new()
    } else {
        format!("not enabled here: {}", missing.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::not_enabled_line;
    use crate::config_format;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let listed = format!("{}[rules.lint.domain_import]\n", config_format::HEADER);
        let line = not_enabled_line(&[&listed], &linter.rules);
        assert!(line.starts_with("not enabled here: "), "{line}");
        assert!(line.contains("LELECORE015 no_comments"), "{line}");
        assert!(!line.contains("LELE016 domain_import"), "{line}");
    }

    #[test]
    fn fully_listed_config_has_no_info_line() {
        let linter = Linter::default();
        let mut text = String::from(config_format::HEADER);
        for rule in &linter.rules {
            let _ = write!(text, "\n[rules.{}.{}]\n", rule.namespace(), rule.name());
        }
        assert_eq!(not_enabled_line(&[&text], &linter.rules), "");
    }
}
