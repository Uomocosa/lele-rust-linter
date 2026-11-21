pub fn normalize_rule_decor(table: &mut toml_edit::Table) {
    let prefix = table
        .decor()
        .prefix()
        .and_then(|raw| raw.as_str())
        .unwrap_or("");
    let comments: Vec<&str> = prefix
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with('#'))
        .collect();
    if comments.is_empty() {
        return;
    }
    let new_prefix = format!("\n{}\n", comments.join("\n"));
    table.decor_mut().set_prefix(new_prefix);
}

#[cfg(test)]
mod tests {
    use super::normalize_rule_decor;

    #[test]
    fn test_usage() {
        let mut table = toml_edit::Table::new();
        table.decor_mut().set_prefix("# LELE001 · Atomic files.\n");
        normalize_rule_decor(&mut table);
        assert_eq!(
            table.decor().prefix().and_then(|raw| raw.as_str()),
            Some("\n# LELE001 · Atomic files.\n")
        );

        let mut noisy = toml_edit::Table::new();
        noisy
            .decor_mut()
            .set_prefix("\n# A user note.\n\n# LELECORE001 · Atomic files.\n\n");
        normalize_rule_decor(&mut noisy);
        assert_eq!(
            noisy.decor().prefix().and_then(|raw| raw.as_str()),
            Some("\n# A user note.\n# LELECORE001 · Atomic files.\n")
        );

        let mut plain = toml_edit::Table::new();
        plain.decor_mut().set_prefix("\n\n");
        normalize_rule_decor(&mut plain);
        assert_eq!(
            plain.decor().prefix().and_then(|raw| raw.as_str()),
            Some("\n\n")
        );
    }
}
