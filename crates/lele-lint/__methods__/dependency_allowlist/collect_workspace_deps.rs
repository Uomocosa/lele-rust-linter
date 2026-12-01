use std::collections::BTreeSet;
use std::path::Path;
use std::path::PathBuf;

use crate::Project;

pub fn collect_workspace_deps(
    cargo: &toml::Value,
    workspace_deps: Option<&toml::value::Table>,
    crate_dir: &Path,
    workspace_root: &Path,
    member_dirs: &[PathBuf],
) -> Vec<String> {
    let mut tables: Vec<&toml::value::Table> = Vec::new();
    if let Some(root) = cargo.as_table() {
        for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
            if let Some(table) = root.get(section).and_then(|value| value.as_table()) {
                tables.push(table);
            }
        }
        if let Some(target) = root.get("target").and_then(|value| value.as_table()) {
            for (_, cfg) in target {
                let Some(cfg) = cfg.as_table() else {
                    continue;
                };
                for section in ["dependencies", "dev-dependencies", "build-dependencies"] {
                    if let Some(table) = cfg.get(section).and_then(|value| value.as_table()) {
                        tables.push(table);
                    }
                }
            }
        }
    }
    let mut names = BTreeSet::new();
    for table in tables {
        for (key, spec) in table {
            let Some(spec) = spec.as_table() else {
                continue;
            };
            let name = spec
                .get("package")
                .and_then(|value| value.as_str())
                .unwrap_or(key)
                .to_owned();
            if spec
                .get("workspace")
                .is_some_and(|value| value.as_bool() == Some(true))
            {
                let resolves_to_member = workspace_deps
                    .and_then(|deps| deps.get(&name).or_else(|| deps.get(key)))
                    .and_then(|entry| entry.as_table())
                    .and_then(|entry| entry.get("path"))
                    .and_then(|value| value.as_str())
                    .is_some_and(|path| {
                        let resolved = Project::lexical_absolute(&workspace_root.join(path));
                        member_dirs
                            .iter()
                            .any(|member| Project::lexical_absolute(member) == resolved)
                    });
                if resolves_to_member {
                    names.insert(name);
                }
                continue;
            }
            let Some(path) = spec.get("path").and_then(|value| value.as_str()) else {
                continue;
            };
            if Project::lexical_absolute(&crate_dir.join(path)).starts_with(workspace_root) {
                names.insert(name);
            }
        }
    }
    names.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        let cargo: toml::Value =
            "[package]\nname = \"demo\"\n[dependencies]\nlocal = { path = \"vendor/local\" }\nremote = \"1.0\"\n"
                .parse()
                .unwrap();
        let deps = rules::dependency_allowlist::DependencyAllowlist::collect_workspace_deps(
            &cargo,
            None,
            dir.path(),
            dir.path(),
            &[],
        );
        assert_eq!(deps, vec![String::from("local")]);
    }

    #[test]
    fn test_usage_path_outside_workspace_is_external() {
        let dir = tempfile::tempdir().unwrap();
        let cargo: toml::Value =
            "[package]\nname = \"demo\"\n[dependencies]\nsibling = { path = \"../../sibling\" }\n"
                .parse()
                .unwrap();
        let deps = rules::dependency_allowlist::DependencyAllowlist::collect_workspace_deps(
            &cargo,
            None,
            &dir.path().join("crates").join("demo"),
            &dir.path().join("crates"),
            &[],
        );
        assert_eq!(deps, Vec::<String>::new());
    }

    #[test]
    fn test_usage_dev_build_and_target_sections_count() {
        let dir = tempfile::tempdir().unwrap();
        let cargo: toml::Value = "[package]\nname = \"demo\"\n\
             [dev-dependencies]\ndev_local = { path = \"dev_local\" }\n\
             [build-dependencies]\nbuild_local = { path = \"build_local\" }\n\
             [target.'cfg(unix)'.dependencies]\ntarget_local = { path = \"target_local\" }\n\
             [target.'cfg(unix)'.dev-dependencies]\ntarget_dev = \"1.0\"\n"
            .parse()
            .unwrap();
        let deps = rules::dependency_allowlist::DependencyAllowlist::collect_workspace_deps(
            &cargo,
            None,
            dir.path(),
            dir.path(),
            &[],
        );
        assert_eq!(
            deps,
            vec![
                String::from("build_local"),
                String::from("dev_local"),
                String::from("target_local"),
            ]
        );
    }

    #[test]
    fn test_usage_workspace_true_needs_a_path_entry() {
        let dir = tempfile::tempdir().unwrap();
        let cargo: toml::Value =
            "[package]\nname = \"demo\"\n[dependencies]\nshared = { workspace = true }\nplain = { workspace = true }\nabsent = { workspace = true }\n"
                .parse()
                .unwrap();
        let workspace: toml::Value =
            "[workspace]\n[workspace.dependencies]\nshared = { path = \"crates/shared\" }\nplain = \"1.0\"\n"
                .parse()
                .unwrap();
        let workspace_deps = workspace
            .get("workspace")
            .and_then(|value| value.get("dependencies"))
            .and_then(|value| value.as_table());
        let deps = rules::dependency_allowlist::DependencyAllowlist::collect_workspace_deps(
            &cargo,
            workspace_deps,
            dir.path(),
            dir.path(),
            &[dir.path().join("crates").join("shared")],
        );
        assert_eq!(deps, vec![String::from("shared")]);
    }

    #[test]
    fn test_usage_package_rename_is_honored() {
        let dir = tempfile::tempdir().unwrap();
        let cargo: toml::Value =
            "[package]\nname = \"demo\"\n[dependencies]\nshort = { package = \"shared\", path = \"vendor/shared\" }\n"
                .parse()
                .unwrap();
        let deps = rules::dependency_allowlist::DependencyAllowlist::collect_workspace_deps(
            &cargo,
            None,
            dir.path(),
            dir.path(),
            &[],
        );
        assert_eq!(deps, vec![String::from("shared")]);
    }

    #[test]
    fn test_usage_workspace_true_resolves_member_not_outside_path() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("workspace");
        let cargo: toml::Value = "[package]\nname = \"demo\"\n\
             [dependencies]\nexternal = { workspace = true }\nshared = { workspace = true }\n"
            .parse()
            .unwrap();
        let workspace: toml::Value = "[workspace]\n[workspace.dependencies]\n\
             external = { path = \"../external-macros\" }\nshared = { path = \"crates/shared\" }\n"
            .parse()
            .unwrap();
        let workspace_deps = workspace
            .get("workspace")
            .and_then(|value| value.get("dependencies"))
            .and_then(|value| value.as_table());
        let deps = rules::dependency_allowlist::DependencyAllowlist::collect_workspace_deps(
            &cargo,
            workspace_deps,
            &root.join("crates/demo"),
            &root,
            &[root.join("crates/shared")],
        );
        assert_eq!(deps, vec![String::from("shared")]);
    }
}
