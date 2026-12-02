use std::path::PathBuf;

use crate::Config;

pub fn layout_methods_root(config: &Config) -> PathBuf {
    let Some(config) = config.as_ref() else {
        return PathBuf::from("__methods__");
    };
    if config.project.layout.methods_root.as_os_str().is_empty() {
        return PathBuf::from("__methods__");
    }
    config.project.layout.methods_root.clone()
}

#[cfg(test)]
mod tests {
    use super::layout_methods_root;
    use crate::Config;
    use crate::CrateLintConfig;

    #[test]
    fn test_usage() {
        assert_eq!(
            layout_methods_root(&Config::default()),
            std::path::PathBuf::from("__methods__")
        );
        let config: CrateLintConfig =
            toml::from_str("[project.layout]\nmethods_root = \"custom_methods\"\n").unwrap();
        assert_eq!(
            layout_methods_root(&Config(Some(config))),
            std::path::PathBuf::from("custom_methods")
        );
    }
}
