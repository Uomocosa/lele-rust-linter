use crate::methods;
use crate::Error;
use crate::RuleOrderKey;

pub fn rule_order_key(table_name: &str, table: &toml_edit::Table) -> Result<RuleOrderKey, Error> {
    let code = methods::config_format::code_from_comment(table).ok_or_else(|| {
        Error::MissingRuleCodeComment {
            table: table_name.to_owned(),
        }
    })?;
    Ok(RuleOrderKey {
        group: methods::config_format::rule_group(&code),
        number: methods::config_format::rule_number(&code)?,
        code,
    })
}

#[cfg(test)]
mod tests {
    use super::rule_order_key;
    use crate::Error;
    use crate::RuleGroup;

    #[test]
    fn test_usage() {
        let mut table = toml_edit::Table::new();
        table
            .decor_mut()
            .set_prefix("\n# LELEBEVYTEST001 · Bevy test rules.\n");
        let key = rule_order_key("lele.rules.bevy.some_rule", &table).unwrap();
        assert_eq!(key.group, RuleGroup::BevyTest);
        assert_eq!(key.number, 1);
        assert_eq!(key.code, "LELEBEVYTEST001");

        let plain = toml_edit::Table::new();
        assert!(matches!(
            rule_order_key("lele.rules.lint.some_rule", &plain),
            Err(Error::MissingRuleCodeComment { table }) if table == "lele.rules.lint.some_rule"
        ));
    }
}
