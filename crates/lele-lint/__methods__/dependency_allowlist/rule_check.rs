use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::rules;
use crate::Config;
use crate::Project;
use crate::RuleViolation;
use crate::WorkspaceConfig;

pub fn rule_check(
    _self: &rules::dependency_allowlist::DependencyAllowlist,
    project: &Project,
) -> Vec<RuleViolation> {
    let cargo_path = project.root.join("Cargo.toml");
    let cargo_text = match std::fs::read_to_string(&cargo_path) {
        Ok(text) => text,
        Err(_) => return Vec::new(),
    };
    let cargo: toml::Value = match cargo_text.parse() {
        Ok(value) => value,
        Err(_) => return Vec::new(),
    };
    let (workspace_root, member_dirs) = match WorkspaceConfig::find_start(&project.root) {
        Ok((config, root)) => match config.member_dirs(&root) {
            Ok(dirs) => (root, dirs),
            Err(_) => return Vec::new(),
        },
        Err(_) => (project.root.clone(), vec![project.root.clone()]),
    };
    let mut alias_to_package: BTreeMap<String, String> = BTreeMap::new();
    let mut package_to_depends: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for dir in &member_dirs {
        let package = std::fs::read_to_string(dir.join("Cargo.toml"))
            .ok()
            .and_then(|text| text.parse::<toml::Value>().ok())
            .and_then(|value| {
                value
                    .get("package")
                    .and_then(|package| package.get("name"))
                    .and_then(|name| name.as_str())
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        if package.is_empty() {
            continue;
        }
        alias_to_package.insert(
            rules::dependency_allowlist::DependencyAllowlist::canonical_dep_name(&package),
            package.clone(),
        );
        if let Some(dir_name) = dir.file_name().and_then(|name| name.to_str()) {
            alias_to_package.insert(
                rules::dependency_allowlist::DependencyAllowlist::canonical_dep_name(dir_name),
                package.clone(),
            );
        }
        let depends = Config::try_from_crate_path(&dir.join("lele.toml"))
            .map(|crate_file| crate_file.package.depends_on)
            .unwrap_or_default();
        package_to_depends.insert(package, depends);
    }
    let workspace_value: Option<toml::Value> =
        std::fs::read_to_string(workspace_root.join("Cargo.toml"))
            .ok()
            .and_then(|text| text.parse().ok());
    let workspace_deps = workspace_value
        .as_ref()
        .and_then(|value| value.get("workspace"))
        .and_then(|value| value.get("dependencies"))
        .and_then(|value| value.as_table());
    let deps = rules::dependency_allowlist::DependencyAllowlist::collect_workspace_deps(
        &cargo,
        workspace_deps,
        &project.root,
        &workspace_root,
        &member_dirs,
    );
    let lele_path = project.config_base().join("lele.toml");
    let own_depends: Vec<String> = Config::try_from_crate_path(&lele_path)
        .map(|crate_file| crate_file.package.depends_on)
        .unwrap_or_default();
    let self_name: String = cargo
        .get("package")
        .and_then(|package| package.get("name"))
        .and_then(|name| name.as_str())
        .unwrap_or("")
        .to_owned();
    let mut violations = Vec::new();
    for dep in &deps {
        let canonical = rules::dependency_allowlist::DependencyAllowlist::canonical_dep_name(dep);
        let resolved = alias_to_package.get(&canonical);
        if resolved.is_some_and(|package| *package == self_name) {
            continue;
        }
        let is_listed = resolved.is_some_and(|package| {
            own_depends.iter().any(|entry| {
                alias_to_package.get(
                    &rules::dependency_allowlist::DependencyAllowlist::canonical_dep_name(entry),
                ) == Some(package)
            })
        });
        if !is_listed {
            violations.push(RuleViolation::from_file(
                cargo_path.clone(),
                rules::dependency_allowlist::DependencyAllowlist::CODE,
                format!("Cargo.toml depends on `{dep}`, not in depends_on = {own_depends:?}"),
            ));
        }
    }
    for entry in &own_depends {
        let canonical = rules::dependency_allowlist::DependencyAllowlist::canonical_dep_name(entry);
        if !alias_to_package.contains_key(&canonical) {
            violations.push(RuleViolation::from_file(
                lele_path.clone(),
                rules::dependency_allowlist::DependencyAllowlist::CODE,
                format!("depends_on lists `{entry}`, which is not a workspace member"),
            ));
        }
    }
    let mut graph: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (package, depends) in &package_to_depends {
        let mut neighbors = BTreeSet::new();
        for entry in depends {
            let canonical =
                rules::dependency_allowlist::DependencyAllowlist::canonical_dep_name(entry);
            if let Some(target) = alias_to_package.get(&canonical) {
                if target != package {
                    neighbors.insert(target.clone());
                }
            }
        }
        graph.insert(package.clone(), neighbors.into_iter().collect());
    }
    if let Some(cycle) =
        rules::dependency_allowlist::DependencyAllowlist::find_depends_cycle(&graph)
    {
        if cycle.contains(&self_name) {
            let chain = cycle
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(" -> ");
            violations.push(RuleViolation::from_file(
                lele_path,
                rules::dependency_allowlist::DependencyAllowlist::CODE,
                format!("depends_on cycle detected: {chain}"),
            ));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use super::rule_check;
    use crate::rules;
    use crate::testing;
    use crate::Project;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(dir.path(), "crates/alpha", "alpha", &[], "");
        testing::write_workspace_member(
            dir.path(),
            "crates/beta",
            "beta",
            &[],
            "[dependencies]\nalpha = { path = \"../alpha\" }\n",
        );
        let project = Project {
            root: dir.path().join("crates/beta"),
            ..Project::default()
        };
        let messages: Vec<String> =
            rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project)
                .into_iter()
                .map(|violation| violation.message)
                .collect();
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("depends on `alpha`"));
        assert!(messages[0].contains("depends_on = []"));
    }

    #[test]
    fn test_usage_listed_dep_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(dir.path(), "crates/alpha", "alpha", &[], "");
        testing::write_workspace_member(
            dir.path(),
            "crates/beta",
            "beta",
            &["alpha"],
            "[dependencies]\nalpha = { path = \"../alpha\" }\n",
        );
        let project = Project {
            root: dir.path().join("crates/beta"),
            ..Project::default()
        };
        assert!(rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project).is_empty());
    }

    #[test]
    fn test_usage_dir_name_alias_is_accepted() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(
            dir.path(),
            "crates/rule-engine",
            "verdigris-rule-engine",
            &[],
            "",
        );
        testing::write_workspace_member(
            dir.path(),
            "crates/ui",
            "ui",
            &["rule-engine"],
            "[dependencies]\nverdigris-rule-engine = { path = \"../rule-engine\" }\n",
        );
        let project = Project {
            root: dir.path().join("crates/ui"),
            ..Project::default()
        };
        assert!(rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project).is_empty());
    }

    #[test]
    fn test_usage_unknown_depends_on_name_errors() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(dir.path(), "crates/beta", "beta", &["frobnicate"], "");
        let project = Project {
            root: dir.path().join("crates/beta"),
            ..Project::default()
        };
        let messages: Vec<String> =
            rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project)
                .into_iter()
                .map(|violation| violation.message)
                .collect();
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("depends_on lists `frobnicate`"));
    }

    #[test]
    fn test_usage_self_dependency_is_allowed() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(
            dir.path(),
            "crates/beta",
            "beta",
            &[],
            "[dev-dependencies]\nbeta = { path = \".\", features = [\"testing\"] }\n",
        );
        let project = Project {
            root: dir.path().join("crates/beta"),
            ..Project::default()
        };
        assert!(rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project).is_empty());
    }

    #[test]
    fn test_usage_dev_build_and_target_deps_count() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(dir.path(), "crates/alpha", "alpha", &[], "");
        testing::write_workspace_member(dir.path(), "crates/gamma", "gamma", &[], "");
        testing::write_workspace_member(
            dir.path(),
            "crates/beta",
            "beta",
            &[],
            "[dev-dependencies]\nalpha = { path = \"../alpha\" }\n\
             [build-dependencies]\nremote = \"1.0\"\n\
             [target.'cfg(unix)'.dependencies]\ngamma = { path = \"../gamma\" }\n",
        );
        let project = Project {
            root: dir.path().join("crates/beta"),
            ..Project::default()
        };
        let messages: Vec<String> =
            rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project)
                .into_iter()
                .map(|violation| violation.message)
                .collect();
        assert_eq!(messages.len(), 2);
        assert!(messages
            .iter()
            .any(|message| message.contains("depends on `alpha`")));
        assert!(messages
            .iter()
            .any(|message| message.contains("depends on `gamma`")));
    }

    #[test]
    fn test_usage_workspace_true_path_dep_counts() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[workspace]\n[workspace.dependencies]\nshared = { path = \"crates/shared\" }\nplain = \"1.0\"\n",
        )
        .unwrap();
        testing::write_workspace_member(dir.path(), "crates/shared", "shared", &[], "");
        testing::write_workspace_member(
            dir.path(),
            "crates/app",
            "app",
            &[],
            "[dependencies]\nshared = { workspace = true }\nplain = { workspace = true }\n",
        );
        let project = Project {
            root: dir.path().join("crates/app"),
            ..Project::default()
        };
        let messages: Vec<String> =
            rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project)
                .into_iter()
                .map(|violation| violation.message)
                .collect();
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("depends on `shared`"));
    }

    #[test]
    fn test_usage_workspace_true_path_outside_root_is_external() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("workspace");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::create_dir_all(dir.path().join("external")).unwrap();
        std::fs::write(
            root.join("lele.toml"),
            "[workspace]\nmembers = [\"crates/app\"]\n",
        )
        .unwrap();
        std::fs::write(
            root.join("Cargo.toml"),
            "[workspace]\n[workspace.dependencies]\nexternal = { path = \"../external\" }\n",
        )
        .unwrap();
        testing::write_workspace_member(
            &root,
            "crates/app",
            "app",
            &[],
            "[dependencies]\nexternal = { workspace = true }\n",
        );
        let project = Project {
            root: root.join("crates/app"),
            ..Project::default()
        };
        let messages: Vec<String> =
            rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project)
                .into_iter()
                .map(|violation| violation.message)
                .collect();
        assert!(messages.is_empty(), "{messages:#?}");
    }

    #[test]
    fn test_usage_version_only_deps_are_external() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(
            dir.path(),
            "crates/beta",
            "beta",
            &[],
            "[dependencies]\nremote = \"1.0\"\nremote_table = { version = \"1.0\", features = [\"full\"] }\n",
        );
        let project = Project {
            root: dir.path().join("crates/beta"),
            ..Project::default()
        };
        assert!(rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project).is_empty());
    }

    #[test]
    fn test_usage_in_workspace_path_dep_without_member_errors() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(
            dir.path(),
            "crates/beta",
            "beta",
            &[],
            "[dependencies]\nvendor = { path = \"vendor/lib\" }\n",
        );
        let project = Project {
            root: dir.path().join("crates/beta"),
            ..Project::default()
        };
        let messages: Vec<String> =
            rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project)
                .into_iter()
                .map(|violation| violation.message)
                .collect();
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("depends on `vendor`"));
    }

    #[test]
    fn test_usage_cycle_is_reported_once() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(dir.path(), "crates/a", "a", &["b"], "");
        testing::write_workspace_member(dir.path(), "crates/b", "b", &["a"], "");
        let project = Project {
            root: dir.path().join("crates/a"),
            ..Project::default()
        };
        let messages: Vec<String> =
            rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project)
                .into_iter()
                .map(|violation| violation.message)
                .collect();
        assert_eq!(messages.len(), 1);
        assert!(messages[0].contains("depends_on cycle detected"));
        assert!(messages[0].contains("`a` -> `b` -> `a`"));
    }

    #[test]
    fn test_usage_cycle_elsewhere_is_silent() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_root(dir.path());
        testing::write_workspace_member(dir.path(), "crates/a", "a", &["b"], "");
        testing::write_workspace_member(dir.path(), "crates/b", "b", &["a"], "");
        testing::write_workspace_member(dir.path(), "crates/c", "c", &[], "");
        let project = Project {
            root: dir.path().join("crates/c"),
            ..Project::default()
        };
        let violations = rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_usage_standalone_crate_is_clean() {
        let dir = tempfile::tempdir().unwrap();
        testing::write_workspace_member(
            dir.path(),
            ".",
            "solo",
            &[],
            "[dependencies]\nremote = \"1.0\"\n",
        );
        let project = Project {
            root: dir.path().to_path_buf(),
            ..Project::default()
        };
        let violations = rule_check(&rules::dependency_allowlist::DependencyAllowlist, &project);
        assert!(violations.is_empty());
    }
}
