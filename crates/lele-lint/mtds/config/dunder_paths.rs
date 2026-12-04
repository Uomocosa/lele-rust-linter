use crate::Config;
use crate::DunderPath;

pub fn dunder_paths(config: &Config) -> Vec<DunderPath> {
    let mut merged = DunderPath::defaults();
    if let Some(config) = config.as_ref() {
        merged.extend(config.project.dunder_paths.iter().cloned());
    }
    merged
}

#[cfg(test)]
mod tests {
    use super::dunder_paths;
    use crate::Config;
    use crate::CrateLintConfig;

    #[test]
    fn test_usage() {
        let defaults = dunder_paths(&Config::default());
        assert_eq!(defaults.len(), 3);
        assert_eq!(defaults[0].module_name(), "basic");
        assert_eq!(defaults[1].module_name(), "bevy_systems");
        assert_eq!(defaults[2].module_name(), "traits");
    }

    #[test]
    fn test_usage_appends_configured_dunder_paths() {
        let config: CrateLintConfig =
            toml::from_str("[project]\ndunder_paths = [\"__prelude__.rs\"]\n").unwrap();
        let merged = dunder_paths(&Config(Some(config)));
        assert_eq!(merged.len(), 4);
        assert!(merged[3].is_dunder_file());
    }

    #[test]
    fn test_usage_rejects_non_dunder_config() {
        assert!(
            toml::from_str::<CrateLintConfig>("[project]\ndunder_paths = [\"basic\"]\n").is_err()
        );
        assert!(toml::from_str::<CrateLintConfig>("[project]\ndunder_whitelist = {}\n").is_err());
    }
}
