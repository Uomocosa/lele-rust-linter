use crate::config_format;
use crate::traits::Rule;
use crate::ConfigSync;
use crate::Error;
use crate::SyncOutcome;

pub fn sync_member_text(
    rules: &[Box<dyn Rule>],
    original: &str,
) -> Result<(String, SyncOutcome), Error> {
    let header = config_format::HEADER;
    let mut outcome = SyncOutcome::default();
    let (body, added) = match original.strip_prefix(header) {
        Some(rest) => (rest, false),
        None => (original, true),
    };
    outcome.is_header_added = added;
    let mut doc: toml_edit::DocumentMut =
        body.parse().map_err(|source| Error::SyncParse { source })?;
    for rule in rules {
        let code = rule.code();
        let head = format!("# {code} · ");
        let max_summary = 119usize.saturating_sub(head.chars().count()).min(100);
        let summary = ConfigSync::first_sentence(rule.doc().summary, max_summary);
        let comment = format!("{head}{summary}");
        let qualified = format!("rules.{}.{name}", rule.namespace(), name = rule.name());
        let Some(tables) = doc
            .as_table_mut()
            .get_mut("rules")
            .and_then(toml_edit::Item::as_table_mut)
            .and_then(|rules| {
                rules
                    .get_mut(rule.namespace())
                    .and_then(toml_edit::Item::as_table_mut)
            })
        else {
            continue;
        };
        let Some(item) = tables.get_mut(rule.name()) else {
            continue;
        };
        let Some(table) = item.as_table_mut() else {
            continue;
        };
        table.set_implicit(false);
        let prefix = table
            .decor()
            .prefix()
            .map(|raw| raw.as_str().unwrap_or(""))
            .unwrap_or("");
        let mut lines: Vec<&str> = prefix.split('\n').collect();
        if lines.last().is_some_and(|line| line.is_empty()) {
            lines.pop();
        }
        let code_prefix = format!("# {code}");
        let stale = lines.last().is_some_and(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("# LELE") || trimmed.starts_with(&code_prefix)
        });
        if stale {
            lines.pop();
        } else if lines == [""] {
            lines.push("");
        }
        lines.push(comment.as_str());
        let updated = lines.join("\n") + "\n";
        if updated != prefix {
            table.decor_mut().set_prefix(updated);
            outcome.refreshed.push(qualified);
        }
    }
    let synced = doc.to_string();
    let updated = if added {
        format!("{header}\n{synced}")
    } else {
        format!("{header}{synced}")
    };
    Ok((updated, outcome))
}

#[cfg(test)]
mod tests {
    use super::sync_member_text;
    use crate::config_format;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let original = "[rules.lint.domain_import]\nlevel = \"deny\"\n";
        let (updated, outcome) = sync_member_text(&linter.rules, original).unwrap();
        assert!(outcome.is_header_added);
        assert_eq!(outcome.missing, Vec::<String>::new());
        assert!(updated.contains("# LELE016 ·"));
        let (stable, rerun) = sync_member_text(&linter.rules, &updated).unwrap();
        assert_eq!(stable, updated);
        assert_eq!(rerun.refreshed, Vec::<String>::new());
        assert!(!rerun.is_header_added);
    }

    #[test]
    fn missing_tables_are_never_added() {
        let linter = Linter::default();
        let (updated, outcome) = sync_member_text(&linter.rules, "[package]\n").unwrap();
        assert_eq!(outcome.missing, Vec::<String>::new());
        assert_eq!(outcome.refreshed, Vec::<String>::new());
        assert!(!updated.contains("[rules.lint.domain_import]"));
    }

    #[test]
    fn stale_member_comment_is_refreshed() {
        let linter = Linter::default();
        let header = config_format::HEADER;
        let original =
            format!("{header}# LELE016 old words\n[rules.lint.domain_import]\nlevel = \"deny\"\n");
        let (updated, outcome) = sync_member_text(&linter.rules, &original).unwrap();
        assert_eq!(outcome.refreshed, vec!["rules.lint.domain_import"]);
        assert!(!updated.contains("# LELE016 old words"));
        assert!(updated.contains("# LELE016 ·"));
    }

    #[test]
    fn foreign_table_is_preserved() {
        let linter = Linter::default();
        let original =
            "[rules.lint.domain_import]\nlevel = \"deny\"\n\n[verdigris]\nlevel = \"deny\"\n";
        let (updated, _) = sync_member_text(&linter.rules, original).unwrap();
        assert!(updated.contains("[verdigris]"));
        assert!(updated.contains("level = \"deny\""));
    }
}
