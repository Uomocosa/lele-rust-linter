use crate::ConfigFormat;
use crate::Error;

pub fn assign_rules(doc: &mut toml_edit::DocumentMut, next: usize) -> Result<usize, Error> {
    let mut cursor = next;
    if let Some(rules) = doc
        .as_table_mut()
        .get_mut("rules")
        .and_then(toml_edit::Item::as_table_mut)
    {
        ConfigFormat::reorder_rules(rules)?;
        cursor = ConfigFormat::assign_block(rules, cursor);
    }
    if let Some(rules) = doc
        .as_table_mut()
        .get_mut("lele")
        .and_then(toml_edit::Item::as_table_mut)
        .and_then(|lele| lele.get_mut("rules"))
        .and_then(toml_edit::Item::as_table_mut)
    {
        ConfigFormat::reorder_rules(rules)?;
        cursor = ConfigFormat::assign_block(rules, cursor);
    }
    Ok(cursor)
}

#[cfg(test)]
mod tests {
    use super::assign_rules;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut = concat!(
            "# LELE001 · Atomic files.\n[lele.rules.lint.atomic_file]\nlevel = \"deny\"\n\n",
            "# LELEBEVY001 · Bevy export.\n[lele.rules.bevy.bevy_export]\nlevel = \"deny\"\n",
        )
        .parse()
        .unwrap();
        let next = assign_rules(&mut doc, 4).unwrap();
        assert_eq!(next, 9);
        let rules = doc
            .as_table()
            .get("lele")
            .and_then(toml_edit::Item::as_table)
            .and_then(|lele| lele.get("rules"))
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        assert_eq!(rules.position(), Some(4));
    }

    #[test]
    fn new_top_level_rules_are_ordered() {
        let mut doc: toml_edit::DocumentMut = concat!(
            "# VRDG001 · Local rules.\n[rules.verdigris.local_rule]\nlevel = \"deny\"\n\n",
            "# LELE001 · Atomic files.\n[rules.lint.atomic_file]\nlevel = \"deny\"\n",
        )
        .parse()
        .unwrap();
        assign_rules(&mut doc, 0).unwrap();
        let rendered = doc.to_string();
        let lint = rendered.find("[rules.lint.atomic_file]").unwrap();
        let local = rendered.find("[rules.verdigris.local_rule]").unwrap();
        assert!(lint < local, "{rendered}");
    }
}
