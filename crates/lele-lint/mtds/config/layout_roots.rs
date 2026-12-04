use std::path::PathBuf;

use crate::Config;

pub fn layout_roots(config: &Config) -> Vec<PathBuf> {
    let Some(config) = config.as_ref() else {
        return vec![PathBuf::from("src")];
    };
    if config.project.layout.roots.is_empty() {
        return vec![PathBuf::from("src")];
    }
    config.project.layout.roots.clone()
}

#[cfg(test)]
mod tests {
    use super::layout_roots;
    use crate::Config;
    use crate::CrateLintConfig;

    #[test]
    fn test_usage() {
        assert_eq!(
            layout_roots(&Config::default()),
            vec![std::path::PathBuf::from("src")]
        );
        let config: CrateLintConfig =
            toml::from_str("[project.layout]\nroots = [\"src\", \"ui\"]\n").unwrap();
        assert_eq!(
            layout_roots(&Config(Some(config))),
            vec![
                std::path::PathBuf::from("src"),
                std::path::PathBuf::from("ui")
            ]
        );
    }
}
