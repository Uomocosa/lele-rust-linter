use crate::CrateLintConfig;
use crate::Error;

pub fn validate_rule_knobs(config: &CrateLintConfig) -> Result<(), Error> {
    let Some(tables) = config.rules.get("lint") else {
        return Ok(());
    };
    for (name, table) in tables {
        if name == "test_usage" {
            if let Some(mode) = &table.mode {
                if mode != "branching-only" {
                    return Err(Error::BadRuleSetting {
                        rule: String::from("lint.test_usage"),
                        message: format!(
                            "unknown mode `{mode}`; only `mode = \"branching-only\"` is supported"
                        ),
                    });
                }
            }
            continue;
        }
        if name == "no_tests" || name == "docs" || name == "companion_colocation" {
            if table.mode.is_some() {
                return Err(Error::BadRuleSetting {
                    rule: format!("lint.{name}"),
                    message: String::from("this rule takes no `mode`; only `folders`"),
                });
            }
            continue;
        }
        if table.mode.is_some() || !table.folders.is_empty() {
            return Err(Error::BadRuleSetting {
                rule: format!("lint.{name}"),
                message: String::from(
                    "only `test_usage`, `no_tests`, `docs` and `companion_colocation` take `mode`/`folders`",
                ),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::validate_rule_knobs;
    use crate::CrateLintConfig;
    use crate::Error;

    #[test]
    fn test_usage() {
        let config: CrateLintConfig = toml::from_str(
            "[rules.lint.test_usage]\nmode = \"branching-only\"\nfolders = [\"src/logic\"]\n",
        )
        .unwrap();
        assert!(validate_rule_knobs(&config).is_ok());
    }

    #[test]
    fn test_usage_unknown_mode_is_rejected() {
        let config: CrateLintConfig =
            toml::from_str("[rules.lint.test_usage]\nmode = \"sometimes\"\n").unwrap();
        let error = validate_rule_knobs(&config).unwrap_err();
        assert!(matches!(error, Error::BadRuleSetting { .. }));
    }

    #[test]
    fn test_usage_mode_on_another_rule_is_rejected() {
        let config: CrateLintConfig =
            toml::from_str("[rules.lint.no_comments]\nmode = \"branching-only\"\n").unwrap();
        let error = validate_rule_knobs(&config).unwrap_err();
        assert!(matches!(error, Error::BadRuleSetting { .. }));
    }

    #[test]
    fn test_usage_folders_on_another_rule_are_rejected() {
        let config: CrateLintConfig =
            toml::from_str("[rules.lint.no_comments]\nfolders = [\"src\"]\n").unwrap();
        let error = validate_rule_knobs(&config).unwrap_err();
        assert!(matches!(error, Error::BadRuleSetting { .. }));
    }

    #[test]
    fn test_usage_mode_on_no_tests_is_rejected() {
        let config: CrateLintConfig =
            toml::from_str("[rules.lint.no_tests]\nmode = \"branching-only\"\n").unwrap();
        let error = validate_rule_knobs(&config).unwrap_err();
        assert!(matches!(error, Error::BadRuleSetting { .. }));
    }

    #[test]
    fn test_usage_folders_on_companion_colocation_are_allowed() {
        let config: CrateLintConfig =
            toml::from_str("[rules.lint.companion_colocation]\nfolders = [\"src/terms\"]\n")
                .unwrap();
        assert!(validate_rule_knobs(&config).is_ok());
    }

    #[test]
    fn test_usage_mode_on_companion_colocation_is_rejected() {
        let config: CrateLintConfig =
            toml::from_str("[rules.lint.companion_colocation]\nmode = \"branching-only\"\n")
                .unwrap();
        let error = validate_rule_knobs(&config).unwrap_err();
        assert!(matches!(error, Error::BadRuleSetting { .. }));
    }

    #[test]
    fn test_usage_unknown_key_is_rejected() {
        let result: Result<CrateLintConfig, _> =
            toml::from_str("[rules.lint.test_usage]\nmood = \"branching-only\"\n");
        assert!(result.is_err());
    }
}
