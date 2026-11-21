use crate::ConfigFormat;

pub fn assign_named(doc: &mut toml_edit::DocumentMut, name: &str, next: usize) -> usize {
    let Some(table) = doc
        .as_table_mut()
        .get_mut(name)
        .and_then(toml_edit::Item::as_table_mut)
    else {
        return next;
    };
    ConfigFormat::assign_block(table, next)
}

#[cfg(test)]
mod tests {
    use super::assign_named;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut = "[honesty]\nrequire_honest = true\n".parse().unwrap();
        let next = assign_named(&mut doc, "honesty", 3);
        assert_eq!(next, 4);
        assert_eq!(
            doc.as_table()
                .get("honesty")
                .and_then(toml_edit::Item::as_table)
                .and_then(toml_edit::Table::position),
            Some(3)
        );
        assert_eq!(assign_named(&mut doc, "missing", 3), 3);
    }
}
