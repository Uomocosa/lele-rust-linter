use crate::RuleAlias;

pub fn alias_note(alias: &RuleAlias) -> String {
    match alias.new {
        Some(new_name) => format!(
            "renamed: {} -> {} (old name accepted until the next release)",
            alias.old, new_name
        ),
        None => match alias.removed_code {
            Some(code) => format!("removed: {} ({}) — delete this table", alias.old, code),
            None => format!("removed: {} — delete this table", alias.old),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::alias_note;
    use crate::RuleAlias;

    #[test]
    fn test_usage() {
        let renamed = RuleAlias {
            namespace: "lint",
            old: "method_visibility",
            new: Some("mtds"),
            removed_code: None,
        };
        assert_eq!(
            alias_note(&renamed),
            "renamed: method_visibility -> mtds (old name accepted until the next release)"
        );
        let removed = RuleAlias {
            namespace: "lint",
            old: "method_file_co_location",
            new: None,
            removed_code: Some("LELECORE003"),
        };
        assert_eq!(
            alias_note(&removed),
            "removed: method_file_co_location (LELECORE003) — delete this table"
        );
    }
}
