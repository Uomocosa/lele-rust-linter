use crate::Config;
use crate::Entry;
use crate::Error;
use crate::ModuleInfo;
use crate::Project;

pub fn apply_layout(project: &mut Project, config: &Config) -> Result<(), Error> {
    project.dunder_paths = config.dunder_paths();
    if let Some(section) = config.as_ref() {
        project
            .entry_points
            .clone_from(&section.project.entry_points);
        project
            .inline_trait_methods
            .clone_from(&section.project.inline_trait_methods);
        project
            .e2e_test_dirs
            .clone_from(&section.project.e2e_test_dirs);
        project.boundaries.clone_from(&section.project.boundary);
        project.flat_dirs.clone_from(&section.project.flat_dir);
        project
            .glob_imports
            .clone_from(&section.project.glob_import);
        project.preludes.clone_from(&section.project.prelude);
        Project::apply_rule_knobs(project, config)?;
        project.clippy_allow_whitelist = Vec::new();
        if let Some(rule) = section
            .rules
            .get("lint")
            .and_then(|namespace| namespace.get("no_allow_attributes"))
        {
            for exempt in &rule.exempt {
                let entry = toml::Value::Table(exempt.clone())
                    .try_into()
                    .map_err(|source| Error::BadRuleExempt {
                        rule: "lint.no_allow_attributes".to_string(),
                        source,
                    })?;
                project.clippy_allow_whitelist.push(entry);
            }
        }
        project.collection_wrappers = Vec::new();
        if let Some(rule) = section
            .rules
            .get("lint")
            .and_then(|namespace| namespace.get("no_collection_newtype"))
        {
            for exempt in &rule.exempt {
                let entry = toml::Value::Table(exempt.clone())
                    .try_into()
                    .map_err(|source| Error::BadRuleExempt {
                        rule: "lint.no_collection_newtype".to_string(),
                        source,
                    })?;
                project.collection_wrappers.push(entry);
            }
        }
        project.no_delegates = Vec::new();
        if let Some(rule) = section
            .rules
            .get("lint")
            .and_then(|namespace| namespace.get("atomic_delegates"))
        {
            for exempt in &rule.exempt {
                let entry = toml::Value::Table(exempt.clone())
                    .try_into()
                    .map_err(|source| Error::BadRuleExempt {
                        rule: "lint.atomic_delegates".to_string(),
                        source,
                    })?;
                project.no_delegates.push(entry);
            }
        }
    }

    let roots = config.layout_roots();
    project.layout_roots.clone_from(&roots);
    for root_rel in &roots {
        let abs = project.root.join(root_rel);
        if !abs.is_dir() {
            return Err(Error::NoScanFolder(abs));
        }
    }
    for extra_rel in roots.iter().skip(1) {
        let abs_dir = project.root.join(extra_rel);
        if abs_dir == project.src_dir {
            continue;
        }
        let inner = Entry::walk(&abs_dir, &abs_dir)?;
        let mut prefixed = Vec::new();
        for entry in inner {
            let prefixed_rel = extra_rel.join(&entry.relative_path);
            prefixed.push(Entry {
                relative_path: prefixed_rel,
                absolute_path: entry.absolute_path,
                kind: entry.kind,
            });
        }
        let extra_info = ModuleInfo::build(&prefixed);
        let (parsed, failures) = Entry::parse_all(&prefixed);
        project.extra_src_dirs.push(abs_dir);
        project.entries.extend(prefixed);
        project.module_info.extend(extra_info);
        project.parsed_files.extend(parsed);
        project.parse_failures.extend(failures);
    }

    let methods_root = config.layout_methods_root();
    let methods_dir = project.root.join(&methods_root);
    if !methods_dir.is_dir() {
        return project.fill_rustfmt_answers();
    }

    let entries = Entry::walk(&methods_dir, &methods_dir)?;
    let (parsed_files, parse_failures) = Entry::parse_all(&entries);
    project.methods_dir = Some(methods_dir);
    project.methods_entries = entries;
    project.methods_parsed_files = parsed_files;
    project.parse_failures.extend(parse_failures);
    project.fill_rustfmt_answers()
}

#[cfg(test)]
mod tests {
    use super::apply_layout;
    use crate::Config;
    use crate::CrateLintConfig;
    use crate::Project;

    #[test]
    fn test_usage() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            ..Project::default()
        };
        apply_layout(&mut project, &Config::default()).unwrap();
        assert!(project.methods_dir.is_none());
        std::fs::create_dir_all(dir.path().join("__methods__")).unwrap();
        std::fs::write(
            dir.path().join("__methods__").join("probe.rs"),
            "pub fn probe() {}\n",
        )
        .unwrap();
        apply_layout(&mut project, &Config::default()).unwrap();
        assert!(project.methods_dir.is_some());
    }

    #[test]
    fn test_usage_scans_extra_root_with_prefixed_rel() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::create_dir_all(dir.path().join("ui")).unwrap();
        std::fs::write(dir.path().join("src").join("lib.rs"), "pub mod ui;\n").unwrap();
        std::fs::write(
            dir.path().join("ui").join("discovery.rs"),
            "pub struct Discovery;\n#[cfg(test)] mod tests { #[test] fn test_usage() {} }\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            ..Project::default()
        };
        let config: CrateLintConfig =
            toml::from_str("[project.layout]\nroots = [\"src\", \"ui\"]\n").unwrap();
        apply_layout(&mut project, &Config(Some(config))).unwrap();
        assert!(project
            .parsed_files
            .contains_key(&std::path::PathBuf::from("ui/discovery.rs")));
        assert_eq!(project.extra_src_dirs.len(), 1);
    }

    #[test]
    fn test_usage_custom_methods_root_is_used() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::create_dir_all(dir.path().join("custom_methods")).unwrap();
        std::fs::write(
            dir.path().join("custom_methods").join("probe.rs"),
            "pub fn probe() {}\n",
        )
        .unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            ..Project::default()
        };
        let config: CrateLintConfig =
            toml::from_str("[project.layout]\nmethods_root = \"custom_methods\"\n").unwrap();
        apply_layout(&mut project, &Config(Some(config))).unwrap();
        assert!(project
            .methods_dir
            .is_some_and(|dir| dir.ends_with("custom_methods")));
        assert!(project
            .methods_parsed_files
            .contains_key(&std::path::PathBuf::from("probe.rs")));
    }

    #[test]
    fn test_usage_missing_extra_root_errors() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            ..Project::default()
        };
        let config: CrateLintConfig =
            toml::from_str("[project.layout]\nroots = [\"src\", \"missing\"]\n").unwrap();
        assert!(apply_layout(&mut project, &Config(Some(config))).is_err());
    }
}
