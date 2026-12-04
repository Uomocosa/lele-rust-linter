use crate::ConfigFormat;
use crate::RuleGroup;

pub fn namespace_rank(namespace: &toml_edit::Table) -> RuleGroup {
    namespace
        .iter()
        .filter_map(|(name, item)| {
            item.as_table()
                .and_then(|table| ConfigFormat::rule_order_key(name, table).ok())
        })
        .map(|key| key.group)
        .min()
        .unwrap_or(RuleGroup::Local)
}

#[cfg(test)]
mod tests {
    use super::namespace_rank;
    use crate::RuleGroup;

    #[test]
    fn test_usage() {
        let lint: toml_edit::Table = concat!(
            "# LELECORE001 · Core rules.\n[core_rule]\nlevel = \"deny\"\n\n",
            "# LELETEST001 · Test rules.\n[test_rule]\nlevel = \"deny\"\n",
        )
        .parse::<toml_edit::DocumentMut>()
        .unwrap()
        .into_table();
        assert_eq!(namespace_rank(&lint), RuleGroup::LeleCore);

        let bevy: toml_edit::Table = concat!(
            "# LELEBEVY001 · Bevy rules.\n[bevy_rule]\nlevel = \"deny\"\n\n",
            "# LELEBEVYTEST001 · Bevy test rules.\n[bevy_test_rule]\nlevel = \"deny\"\n",
        )
        .parse::<toml_edit::DocumentMut>()
        .unwrap()
        .into_table();
        assert_eq!(namespace_rank(&bevy), RuleGroup::Bevy);

        let local: toml_edit::Table = "# VRDG001 · Local rules.\n[local_rule]\nlevel = \"deny\"\n"
            .parse::<toml_edit::DocumentMut>()
            .unwrap()
            .into_table();
        assert_eq!(namespace_rank(&local), RuleGroup::Local);

        let empty = toml_edit::Table::new();
        assert_eq!(namespace_rank(&empty), RuleGroup::Local);
    }
}
