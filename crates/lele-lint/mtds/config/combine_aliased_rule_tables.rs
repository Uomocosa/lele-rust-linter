use crate::RuleLevel;
use crate::RuleTable;

pub fn combine_aliased_rule_tables(tables: &[RuleTable]) -> RuleTable {
    let mut merged = RuleTable::default();
    let mut every_table_is_off = !tables.is_empty();
    let mut enabled_level: Option<RuleLevel> = None;
    let mut has_enabled_level = false;
    let mut every_table_is_synthesized_off = true;
    for table in tables {
        if merged.reason.is_none() {
            merged.reason.clone_from(&table.reason);
        }
        if merged.mode.is_none() {
            merged.mode.clone_from(&table.mode);
        }
        merged.exempt.extend(table.exempt.iter().cloned());
        merged.folders.extend(table.folders.iter().cloned());
        every_table_is_synthesized_off &= table.synthesized_off;
        if table.level == Some(RuleLevel::Off) {
            continue;
        }
        every_table_is_off = false;
        if !has_enabled_level {
            enabled_level = table.level;
            has_enabled_level = true;
        }
    }
    merged.level = if every_table_is_off {
        Some(RuleLevel::Off)
    } else {
        enabled_level
    };
    merged.synthesized_off = every_table_is_synthesized_off;
    merged
}

#[cfg(test)]
mod tests {
    use super::combine_aliased_rule_tables;
    use crate::RuleLevel;
    use crate::RuleTable;

    #[test]
    fn test_usage() {
        let off = RuleTable {
            level: Some(RuleLevel::Off),
            reason: Some(String::from("legacy off")),
            exempt: vec![toml::Table::new()],
            ..RuleTable::default()
        };
        let deny = RuleTable {
            level: Some(RuleLevel::Deny),
            exempt: vec![toml::Table::new(), toml::Table::new()],
            folders: vec![std::path::PathBuf::from("src/logic")],
            ..RuleTable::default()
        };
        let merged = combine_aliased_rule_tables(&[off, deny]);
        assert_eq!(merged.level, Some(RuleLevel::Deny));
        assert_eq!(merged.exempt.len(), 3);
        assert_eq!(merged.folders.len(), 1);
        assert_eq!(merged.reason.as_deref(), Some("legacy off"));
    }

    #[test]
    fn off_only_when_every_table_is_off() {
        let first = RuleTable {
            level: Some(RuleLevel::Off),
            reason: Some(String::from("first off")),
            ..RuleTable::default()
        };
        let second = RuleTable {
            level: Some(RuleLevel::Off),
            reason: Some(String::from("second off")),
            ..RuleTable::default()
        };
        let merged = combine_aliased_rule_tables(&[first, second]);
        assert_eq!(merged.level, Some(RuleLevel::Off));
        assert_eq!(merged.reason.as_deref(), Some("first off"));
    }
}
