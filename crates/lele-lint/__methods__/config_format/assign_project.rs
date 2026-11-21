use crate::ConfigFormat;

pub fn assign_project(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    let Some(project) = doc
        .as_table_mut()
        .get_mut("lele")
        .and_then(toml_edit::Item::as_table_mut)
        .and_then(|lele| lele.get_mut("project"))
        .and_then(toml_edit::Item::as_table_mut)
    else {
        return next;
    };
    ConfigFormat::assign_block(project, next)
}

#[cfg(test)]
mod tests {
    use super::assign_project;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut = "[lele.project]\nexclude = [\"target\"]\n\n[[lele.project.boundary]]\nfolder = \"src\"\n"
            .parse()
            .unwrap();
        let next = assign_project(&mut doc, 0);
        assert_eq!(next, 2);
        let boundary = doc
            .as_table()
            .get("lele")
            .and_then(toml_edit::Item::as_table)
            .and_then(|lele| lele.get("project"))
            .and_then(toml_edit::Item::as_table)
            .and_then(|project| project.get("boundary"))
            .and_then(toml_edit::Item::as_array_of_tables)
            .unwrap();
        assert_eq!(
            boundary.get(0).and_then(toml_edit::Table::position),
            Some(1)
        );
    }
}
