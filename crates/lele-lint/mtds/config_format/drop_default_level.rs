pub fn drop_default_level(table: &mut toml_edit::Table) {
    let is_deny = table
        .get("level")
        .and_then(toml_edit::Item::as_str)
        .is_some_and(|level| level == "deny");
    if is_deny && !table.contains_key("reason") {
        table.remove("level");
    }
}

#[cfg(test)]
mod tests {
    use super::drop_default_level;

    #[test]
    fn test_usage() {
        let mut deny: toml_edit::Table = "level = \"deny\"\n"
            .parse::<toml_edit::DocumentMut>()
            .unwrap()
            .into_table();
        drop_default_level(&mut deny);
        assert!(!deny.contains_key("level"));

        let mut deny_reason: toml_edit::Table = "level = \"deny\"\nreason = \"because\"\n"
            .parse::<toml_edit::DocumentMut>()
            .unwrap()
            .into_table();
        drop_default_level(&mut deny_reason);
        assert_eq!(
            deny_reason.get("level").and_then(toml_edit::Item::as_str),
            Some("deny")
        );
        assert!(deny_reason.contains_key("reason"));

        let mut off_reason: toml_edit::Table = "level = \"off\"\nreason = \"legacy\"\n"
            .parse::<toml_edit::DocumentMut>()
            .unwrap()
            .into_table();
        drop_default_level(&mut off_reason);
        assert_eq!(
            off_reason.get("level").and_then(toml_edit::Item::as_str),
            Some("off")
        );
        assert!(off_reason.contains_key("reason"));

        let mut with_exempt: toml_edit::Table =
            "level = \"deny\"\n\n[[exempt]]\npath = \"src/x\"\nreason = \"kept\"\n"
                .parse::<toml_edit::DocumentMut>()
                .unwrap()
                .into_table();
        drop_default_level(&mut with_exempt);
        assert!(!with_exempt.contains_key("level"));
        assert!(with_exempt.contains_key("exempt"));
    }
}
