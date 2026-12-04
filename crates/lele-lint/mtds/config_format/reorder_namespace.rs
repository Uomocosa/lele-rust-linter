use crate::ConfigFormat;
use crate::Error;

pub fn reorder_namespace(namespace: &mut toml_edit::Table) -> Result<(), Error> {
    let mut keyed = Vec::new();
    for (name, mut item) in ConfigFormat::take_items(namespace) {
        let key = {
            let table = item.as_table_mut().ok_or_else(|| Error::BadRuleTable {
                table: name.clone(),
            })?;
            ConfigFormat::drop_default_level(table);
            let key = ConfigFormat::rule_order_key(&name, table)?;
            ConfigFormat::normalize_rule_decor(table);
            key
        };
        keyed.push((key, name, item));
    }
    keyed.sort_by(|(left_key, left_name, _), (right_key, right_name, _)| {
        left_key
            .cmp(right_key)
            .then_with(|| left_name.cmp(right_name))
    });
    for (_, name, item) in keyed {
        namespace.insert(&name, item);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::reorder_namespace;
    use crate::Error;

    #[test]
    fn test_usage() {
        let mut namespace: toml_edit::Table = concat!(
            "# LELE016 · Domain imports.\n[lele_016]\nlevel = \"off\"\nreason = \"legacy\"\n\n",
            "# LELECORE001 · Atomic files.\n[lele_core_001]\nlevel = \"deny\"\n\n",
            "# LELETEST001 · Test rules.\n[lele_test_001]\nlevel = \"deny\"\nreason = \"explicit\"\n",
        )
        .parse::<toml_edit::DocumentMut>()
        .unwrap()
        .into_table();
        reorder_namespace(&mut namespace).unwrap();
        let order: Vec<&str> = namespace.iter().map(|(name, _)| name).collect();
        assert_eq!(order, ["lele_core_001", "lele_016", "lele_test_001"]);

        let core = namespace
            .get("lele_core_001")
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        assert!(!core.contains_key("level"));
        let lele = namespace
            .get("lele_016")
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        assert_eq!(
            lele.get("level").and_then(toml_edit::Item::as_str),
            Some("off")
        );
        assert!(lele.contains_key("reason"));
        let test = namespace
            .get("lele_test_001")
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        assert_eq!(
            test.get("level").and_then(toml_edit::Item::as_str),
            Some("deny")
        );
    }

    #[test]
    fn group_and_numeric_order() {
        let mut namespace: toml_edit::Table = concat!(
            "# LELEBEVYTEST001 · Bevy test rules.\n[bevy_test]\n\n",
            "# VRDG001 · Local rules.\n[local]\n\n",
            "# LELE011 · Eleven.\n[lele_011]\n\n",
            "# LELE004 · Four.\n[lele_004]\n\n",
            "# LELECORE010 · Core ten.\n[core_010]\n\n",
            "# LELECORE009 · Core nine.\n[core_009]\n\n",
            "# LELETEST001 · Lele test rules.\n[lele_test]\n\n",
            "# LELEBEVY001 · Bevy rules.\n[bevy]\n\n",
            "# LELECORE001 · Core one.\n[core]\n\n",
        )
        .parse::<toml_edit::DocumentMut>()
        .unwrap()
        .into_table();
        reorder_namespace(&mut namespace).unwrap();
        let order: Vec<&str> = namespace.iter().map(|(name, _)| name).collect();
        assert_eq!(
            order,
            [
                "core",
                "core_009",
                "core_010",
                "lele_004",
                "lele_011",
                "lele_test",
                "bevy",
                "bevy_test",
                "local",
            ]
        );
    }

    #[test]
    fn missing_comment() {
        let mut namespace: toml_edit::Table = "[no_comment]\nlevel = \"deny\"\n"
            .parse::<toml_edit::DocumentMut>()
            .unwrap()
            .into_table();
        assert!(matches!(
            reorder_namespace(&mut namespace),
            Err(Error::MissingRuleCodeComment { table }) if table == "no_comment"
        ));
    }
}
