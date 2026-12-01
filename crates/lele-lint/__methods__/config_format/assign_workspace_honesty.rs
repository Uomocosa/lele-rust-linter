use crate::ConfigFormat;

pub fn assign_workspace_honesty(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    let Some(honesty) = doc
        .as_table_mut()
        .get_mut("workspace")
        .and_then(toml_edit::Item::as_table_mut)
        .and_then(|workspace| workspace.get_mut("honesty"))
        .and_then(toml_edit::Item::as_table_mut)
    else {
        return next;
    };
    ConfigFormat::assign_block(honesty, next)
}

#[cfg(test)]
mod tests {
    use super::assign_workspace_honesty;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut =
            "[workspace]\nmembers = []\n\n[workspace.honesty]\ndeclared_dishonest = []\n"
                .parse()
                .unwrap();
        let next = assign_workspace_honesty(&mut doc, 2);
        assert!(next > 2);
        let honesty = doc
            .as_table()
            .get("workspace")
            .and_then(toml_edit::Item::as_table)
            .and_then(|workspace| workspace.get("honesty"))
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        assert_eq!(honesty.position(), Some(2));
    }

    #[test]
    fn missing_honesty_leaves_cursor() {
        let mut doc: toml_edit::DocumentMut = "[workspace]\n".parse().unwrap();
        assert_eq!(assign_workspace_honesty(&mut doc, 2), 2);
    }
}
