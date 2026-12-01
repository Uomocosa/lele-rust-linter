use crate::config_format;
use crate::traits::Rule;
use crate::ConfigSync;
use crate::Error;
use crate::SyncOutcome;

pub fn sync_workspace_text(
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
        ConfigSync::ensure_workspace_rule_table(&mut doc, rule.as_ref(), &mut outcome);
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
    use super::sync_workspace_text;
    use crate::Linter;

    #[test]
    fn test_usage() {
        let linter = Linter::default();
        let (updated, outcome) = sync_workspace_text(&linter.rules, "[workspace]\n").unwrap();
        assert!(outcome.is_header_added);
        assert_ne!(outcome.missing, Vec::<String>::new());
        assert!(updated.contains("[workspace.rules.lint.domain_import]"));
        assert!(updated.contains("level = \"deny\""));
        let (stable, rerun) = sync_workspace_text(&linter.rules, &updated).unwrap();
        assert_eq!(stable, updated);
        assert_eq!(rerun.missing, Vec::<String>::new());
        assert_eq!(rerun.refreshed, Vec::<String>::new());
        assert!(!rerun.is_header_added);
    }

    #[test]
    fn stale_workspace_comment_is_refreshed() {
        let linter = Linter::default();
        let (updated, _) = sync_workspace_text(&linter.rules, "[workspace]\n").unwrap();
        let stale = updated.replace("# LELE016 ·", "# LELE016 old words");
        assert!(stale.contains("# LELE016 old words"));
        let (fixed, rerun) = sync_workspace_text(&linter.rules, &stale).unwrap();
        assert!(!fixed.contains("# LELE016 old words"));
        assert!(rerun
            .refreshed
            .contains(&String::from("workspace.rules.lint.domain_import")));
    }

    #[test]
    fn legacy_file_gets_no_workspace_tables() {
        let linter = Linter::default();
        let (updated, outcome) = sync_workspace_text(&linter.rules, "[lele.project]\n").unwrap();
        assert_eq!(outcome.missing, Vec::<String>::new());
        assert!(!updated.contains("[workspace.rules."));
    }
}
