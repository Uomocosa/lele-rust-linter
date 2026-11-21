pub fn code_from_comment(table: &toml_edit::Table) -> Option<String> {
    table
        .decor()
        .prefix()
        .and_then(|raw| raw.as_str())
        .and_then(|prefix| {
            prefix
                .lines()
                .filter_map(|line| line.strip_prefix("# "))
                .filter_map(|rest| rest.split_once(" · ").map(|(code, _)| code.trim()))
                .rfind(|code| {
                    code.chars()
                        .all(|ch| ch.is_ascii_uppercase() || ch.is_ascii_digit())
                })
        })
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::code_from_comment;

    #[test]
    fn test_usage() {
        let mut table = toml_edit::Table::new();
        table
            .decor_mut()
            .set_prefix("\n# LELEBEVYTEST001 · Bevy test rules.\n");
        assert_eq!(
            code_from_comment(&table),
            Some("LELEBEVYTEST001".to_owned())
        );

        let plain = toml_edit::Table::new();
        assert_eq!(code_from_comment(&plain), None);
    }
}
