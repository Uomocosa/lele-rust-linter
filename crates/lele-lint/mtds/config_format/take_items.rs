pub fn take_items(table: &mut toml_edit::Table) -> Vec<(String, toml_edit::Item)> {
    let mut names: Vec<String> = table.iter().map(|(name, _)| name.to_owned()).collect();
    names.reverse();
    let mut items = Vec::with_capacity(names.len());
    while let Some(name) = names.pop() {
        if let Some(item) = table.remove(&name) {
            items.push((name, item));
        }
    }
    items
}

#[cfg(test)]
mod tests {
    use super::take_items;

    #[test]
    fn test_usage() {
        let mut table: toml_edit::Table = "first = 1\nsecond = 2\n"
            .parse::<toml_edit::DocumentMut>()
            .unwrap()
            .into_table();
        let items = take_items(&mut table);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].0, "first");
        assert_eq!(items[1].0, "second");
        assert!(table.is_empty());
    }
}
