pub fn assign_workspace(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    let Some(table) = doc
        .as_table_mut()
        .get_mut("workspace")
        .and_then(toml_edit::Item::as_table_mut)
    else {
        return next;
    };
    let ordering = next.saturating_add(1);
    table.set_position(next);
    ordering
}

#[cfg(test)]
mod tests {
    use super::assign_workspace;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut =
            "[package]\ninherit_all = false\n\n[workspace]\nmembers = []\n"
                .parse()
                .unwrap();
        let next = assign_workspace(&mut doc, 0);
        assert_eq!(next, 1);
        let workspace = doc
            .as_table()
            .get("workspace")
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        assert_eq!(workspace.position(), Some(0));
        assert_eq!(assign_workspace(&mut doc, 5), 6);
    }

    #[test]
    fn missing_workspace_leaves_cursor() {
        let mut doc: toml_edit::DocumentMut = "[package]\n".parse().unwrap();
        assert_eq!(assign_workspace(&mut doc, 2), 2);
    }
}
