use crate::ConfigFormat;
use crate::Error;
use crate::RuleGroup;

pub fn reorder_rules(rules: &mut toml_edit::Table) -> Result<(), Error> {
    let mut namespaces = ConfigFormat::take_items(rules);
    for (_, item) in &mut namespaces {
        if let Some(namespace) = item.as_table_mut() {
            ConfigFormat::reorder_namespace(namespace)?;
        }
    }
    namespaces.sort_by_key(|(name, item)| {
        let rank = item
            .as_table()
            .map_or(RuleGroup::Local, ConfigFormat::namespace_rank);
        (rank, name.clone())
    });
    for (name, item) in namespaces {
        rules.insert(&name, item);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::reorder_rules;

    #[test]
    fn test_usage() {
        let mut rules: toml_edit::Table = concat!(
            "[bevy]\n",
            "# LELEBEVY001 · Bevy rules.\n[bevy.bevy_rule]\nlevel = \"deny\"\n\n",
            "# LELEBEVYTEST001 · Bevy test rules.\n[bevy.bevy_test_rule]\nlevel = \"deny\"\n\n",
            "[lint]\n",
            "# LELETEST001 · Lele test rules.\n[lint.test_rule]\nlevel = \"deny\"\n\n",
            "# LELE004 · Lele rules.\n[lint.lele_rule]\nlevel = \"deny\"\n\n",
            "# LELECORE001 · Core rules.\n[lint.core_rule]\nlevel = \"deny\"\n\n",
            "[verdigris]\n",
            "# VRDG001 · Local rules.\n[verdigris.local_rule]\nlevel = \"deny\"\n",
        )
        .parse::<toml_edit::DocumentMut>()
        .unwrap()
        .into_table();
        reorder_rules(&mut rules).unwrap();
        let order: Vec<&str> = rules.iter().map(|(name, _)| name).collect();
        assert_eq!(order, ["lint", "bevy", "verdigris"]);

        let lint = rules
            .get("lint")
            .and_then(toml_edit::Item::as_table)
            .unwrap();
        let lint_order: Vec<&str> = lint.iter().map(|(name, _)| name).collect();
        assert_eq!(lint_order, ["core_rule", "lele_rule", "test_rule"]);

        let once = rules.to_string();
        reorder_rules(&mut rules).unwrap();
        assert_eq!(rules.to_string(), once);
    }
}
