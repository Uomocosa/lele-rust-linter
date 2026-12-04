use crate::ConfigFormat;

pub fn assign_workspace_linter(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    let Some(workspace) = doc
        .as_table_mut()
        .get_mut("workspace")
        .and_then(toml_edit::Item::as_table_mut)
    else {
        return next;
    };
    let Some(linters) = workspace
        .get_mut("linter")
        .and_then(toml_edit::Item::as_array_of_tables_mut)
    else {
        return next;
    };
    let mut cursor = next;
    for linter in linters.iter_mut() {
        cursor = ConfigFormat::assign_block(linter, cursor);
    }
    cursor
}

#[cfg(test)]
mod tests {
    use super::assign_workspace_linter;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut =
            "[workspace]\nmembers = []\n\n[[workspace.linter]]\nname = \"a\"\ncommand = [\"x\"]\n\n[[workspace.linter]]\nname = \"b\"\ncommand = [\"y\"]\n"
                .parse()
                .unwrap();
        let next = assign_workspace_linter(&mut doc, 1);
        assert!(next > 1);
        let linters = doc
            .as_table()
            .get("workspace")
            .and_then(toml_edit::Item::as_table)
            .and_then(|workspace| workspace.get("linter"))
            .and_then(toml_edit::Item::as_array_of_tables)
            .unwrap();
        assert_eq!(linters.get(0).and_then(toml_edit::Table::position), Some(1));
    }

    #[test]
    fn missing_linter_leaves_cursor() {
        let mut doc: toml_edit::DocumentMut = "[workspace]\n".parse().unwrap();
        assert_eq!(assign_workspace_linter(&mut doc, 4), 4);
    }
}
