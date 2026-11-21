pub fn assign_block(table: &mut toml_edit::Table, next: usize) -> usize {
    fn recursion(table: &mut toml_edit::Table, next: usize) -> usize {
        table.set_position(next);
        let mut cursor = next.saturating_add(1);
        for (_, item) in table.iter_mut() {
            match item {
                toml_edit::Item::Table(child) => {
                    cursor = recursion(child, cursor);
                }
                toml_edit::Item::ArrayOfTables(array) => {
                    for child in array.iter_mut() {
                        cursor = recursion(child, cursor);
                    }
                }
                _ => {}
            }
        }
        cursor
    }
    recursion(table, next)
}

#[cfg(test)]
mod tests {
    use super::assign_block;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut = "[lele.project]\nexclude = [\"target\"]\n\n[[lele.project.boundary]]\nfolder = \"src\"\n"
            .parse()
            .unwrap();
        let next = {
            let project = doc
                .as_table_mut()
                .get_mut("lele")
                .and_then(toml_edit::Item::as_table_mut)
                .and_then(|lele| lele.get_mut("project"))
                .and_then(toml_edit::Item::as_table_mut)
                .unwrap();
            assign_block(project, 0)
        };
        let project = doc
            .as_table()
            .get("lele")
            .and_then(toml_edit::Item::as_table)
            .and_then(|lele| lele.get("project"))
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        assert_eq!(project.position(), Some(0));
        assert_eq!(next, 2);
    }
}
