use crate::ConfigFormat;
use crate::Error;

pub fn assign_rules(doc: &mut toml_edit::DocumentMut, next: usize) -> Result<usize, Error> {
    let Some(rules) = doc
        .as_table_mut()
        .get_mut("lele")
        .and_then(toml_edit::Item::as_table_mut)
        .and_then(|lele| lele.get_mut("rules"))
        .and_then(toml_edit::Item::as_table_mut)
    else {
        return Ok(next);
    };
    ConfigFormat::reorder_rules(rules)?;
    let cursor = ConfigFormat::assign_block(rules, next);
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
}
