use std::collections::BTreeSet;

use crate::Project;

pub fn external_crate_names(project: &Project) -> BTreeSet<String> {
    let mut names = BTreeSet::from(["std".to_string(), "core".to_string(), "alloc".to_string()]);
    let Ok(text) = std::fs::read_to_string(project.root.join("Cargo.toml")) else {
        return names;
    };
    let Ok(cargo) = text.parse::<toml::Value>() else {
        return names;
    };
    for section in ["dependencies", "dev-dependencies"] {
        let Some(table) = cargo.get(section).and_then(|value| value.as_table()) else {
            continue;
        };
        for (key, spec) in table {
            let name = spec
                .as_table()
                .and_then(|entry| entry.get("package"))
                .and_then(|value| value.as_str())
                .unwrap_or(key);
            names.insert(name.replace('-', "_"));
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::external_crate_names;
    use crate::Project;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[dependencies]\nfrogmyr = '1.0'\nremote-crate = { version = '1.0' }\n[dev-dependencies]\ndev_helper = '1.0'\n",
        )
        .unwrap();
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        let names = external_crate_names(&project);
        assert!(names.contains("frogmyr"));
        assert!(names.contains("remote_crate"));
        assert!(names.contains("dev_helper"));
        assert!(names.contains("std"));
        assert!(names.contains("core"));
        assert!(names.contains("alloc"));
        assert!(!names.contains("rules"));
    }
}
