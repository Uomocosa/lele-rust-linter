use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use crate::rules;
use crate::Project;
use crate::RuleViolation;

pub fn methods_layout_rule_check(
    _self: &rules::mtds_layout::MtdsLayout,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    let declared = project.collect_declared();
    let multi = project.is_multi_root();
    let shell_roots = if multi {
        project.collect_shell_roots()
    } else {
        BTreeMap::new()
    };

    for (type_snake, declared_type) in &declared {
        for method in &declared_type.methods {
            let expected: Vec<PathBuf> = if multi {
                shell_roots
                    .get(&(type_snake.clone(), method.clone()))
                    .map(|roots| {
                        roots
                            .iter()
                            .map(|root| {
                                Path::new(root)
                                    .join(type_snake)
                                    .join(format!("{method}.rs"))
                            })
                            .collect()
                    })
                    .unwrap_or_default()
            } else {
                vec![Path::new(type_snake).join(format!("{method}.rs"))]
            };
            for rel in &expected {
                match project.methods_parsed_files.get(rel) {
                    Some(file) => violations.extend(
                        rules::mtds_layout::MtdsLayout::check_body(
                            project,
                            type_snake,
                            method,
                            rel,
                            file,
                        ),
                    ),
                    None => violations.push(rules::mtds_layout::MtdsLayout::file_violation(
                        project,
                        rel,
                        format!(
                            "missing `{}/{}` for `{type_snake}::{method}` — create it with `pub fn {method}` (receiver as first argument) and a `test_usage` test; a one-liner body is inlined in `{type_snake}.rs` instead, never padded",
                            project.methods_root_name(),
                            rel.display()
                        ),
                    )),
                }
            }
        }

        if multi {
            violations.extend(rules::mtds_layout::MtdsLayout::check_type_indexes(
                project,
                &shell_roots,
                type_snake,
            ));
        } else {
            violations.extend(rules::mtds_layout::MtdsLayout::check_type_index(
                project,
                type_snake,
                declared_type,
            ));
        }
    }

    violations.extend(rules::mtds_layout::MtdsLayout::check_orphans(
        project,
        &declared,
        &shell_roots,
        multi,
    ));

    if !declared.is_empty() {
        if multi {
            violations.extend(rules::mtds_layout::MtdsLayout::check_root_indexes(
                project, &declared,
            ));
        } else {
            violations.extend(rules::mtds_layout::MtdsLayout::check_root_index(
                project, &declared,
            ));
        }
    }

    if multi {
        violations.extend(rules::mtds_layout::MtdsLayout::check_duplicates(project));
        violations.extend(rules::mtds_layout::MtdsLayout::check_root_collisions(
            project,
        ));
    }

    violations.extend(rules::mtds_layout::MtdsLayout::check_type_name_collisions(
        project, &declared,
    ));

    violations
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::methods_layout_rule_check;
    use crate::rules;
    use crate::rules::mtds_layout::MtdsLayout;
    use crate::Entry;
    use crate::EntryKind;
    use crate::Project;

    #[test]
    fn test_usage() {
        let rule = rules::mtds_layout::MtdsLayout;
        let project = Project::default();
        assert!(methods_layout_rule_check(&rule, &project).is_empty());
    }

    #[test]
    fn test_usage_type_name_collision_reported() {
        let mut project = Project::default();
        for rel in [PathBuf::from("a/foo.rs"), PathBuf::from("b/foo.rs")] {
            project.parsed_files.insert(
                rel,
                syn::parse_str(
                    "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn spin(&self) {} }\n",
                )
                .unwrap(),
            );
        }
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        let collisions: Vec<_> = violations
            .iter()
            .filter(|d| d.message.contains("rename one of the types"))
            .collect();
        assert_eq!(
            collisions.len(),
            2,
            "expected 2 collisions, got {violations:?}"
        );
        assert!(collisions.iter().all(|d| d.code == MtdsLayout::CODE));
        assert!(collisions
            .iter()
            .any(|d| d.message.contains("`Foo` in `a/foo.rs`")
                && d.message.contains("`Foo` in `b/foo.rs`")));

        let mut shell_less = Project::default();
        shell_less.parsed_files.insert(
            PathBuf::from("a/foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Foo { pub fn spin(&self) {} }\n",
            )
            .unwrap(),
        );
        shell_less.parsed_files.insert(
            PathBuf::from("b/foo.rs"),
            syn::parse_str("pub struct Foo;\n").unwrap(),
        );
        let violations = methods_layout_rule_check(&MtdsLayout, &shell_less);
        assert!(
            !violations
                .iter()
                .any(|d| d.message.contains("rename one of the types")),
            "shell-less Foo must not collide: {violations:?}"
        );

        let mut same_file = Project::default();
        same_file.parsed_files.insert(
            PathBuf::from("terms/host.rs"),
            syn::parse_str(
                "pub struct Host { count: u32 }\npub struct HostFrom { count: u32 }\n#[atomic_delegates]\nimpl Host { pub fn reset(&self) {} }\n#[atomic_delegates]\nimpl HostFrom { pub fn go(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = methods_layout_rule_check(&MtdsLayout, &same_file);
        assert!(
            !violations
                .iter()
                .any(|d| d.message.contains("rename one of the types")),
            "same-file types with different snakes must not collide: {violations:?}"
        );
    }

    #[test]
    fn test_usage_missing_body_names_remediation() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("widget.rs"),
            syn::parse_str(
                "pub struct Widget;\n#[atomic_delegates]\nimpl Widget { pub fn spin(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        let body = violations
            .iter()
            .find(|d| d.message.contains("mtds/widget/spin.rs"))
            .expect("missing-body diagnostic");
        assert!(body.message.contains("pub fn spin"));
        assert!(body.message.contains("test_usage"));
    }

    #[test]
    fn test_usage_short_body_demands_inline() {
        let dir = tempfile::tempdir().unwrap();
        let widget =
            "pub struct Widget;\n#[atomic_delegates]\nimpl Widget { pub fn spin(&self) {} }\n";
        let spin = "pub fn spin(w: &mut Widget) { w.spin_once() }\n";
        std::fs::write(dir.path().join("widget.rs"), widget).unwrap();
        std::fs::create_dir_all(dir.path().join("methods/widget")).unwrap();
        std::fs::write(dir.path().join("methods/widget/spin.rs"), spin).unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().to_path_buf(),
            methods_dir: Some(dir.path().join("methods")),
            ..Project::default()
        };
        project
            .parsed_files
            .insert(PathBuf::from("widget.rs"), syn::parse_str(widget).unwrap());
        project.methods_parsed_files.insert(
            PathBuf::from("widget/spin.rs"),
            syn::parse_str(spin).unwrap(),
        );
        project.fill_rustfmt_answers().unwrap();
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        assert!(
            violations
                .iter()
                .any(|d| d.message.contains("body is a one-liner")),
            "expected inline diagnostic, got {violations:?}"
        );
    }

    #[test]
    fn test_usage_multi_statement_body_is_clean() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("widget.rs"),
            syn::parse_str(
                "pub struct Widget;\n#[atomic_delegates]\nimpl Widget { pub fn spin(&self) {} }\n",
            )
            .unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("widget/spin.rs"),
            syn::parse_str(
                "pub fn spin(w: &mut Widget) {\n    let n = w.count;\n    w.count = n + 1;\n}\n",
            )
            .unwrap(),
        );
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        assert!(!violations
            .iter()
            .any(|d| d.message.contains("body is a one-liner")));
    }

    #[test]
    fn test_usage_trait_shell_demands_mirror_file() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("foo.rs"),
            syn::parse_str(
                "pub struct Foo;\n#[atomic_delegates]\nimpl Rule for Foo { fn rule_check(&self) {} }",
            )
            .unwrap(),
        );
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        let body = violations
            .iter()
            .find(|d| d.message.contains("mtds/foo/rule_check.rs"))
            .expect("missing-mirror diagnostic for trait shell method");
        assert!(body.message.contains("pub fn rule_check"));
        assert!(body.message.contains("test_usage"));
    }

    #[test]
    fn test_usage_companion_shell_demands_mirror_file() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("terms/host.rs"),
            syn::parse_str(
                "pub struct Host { count: u32 }\npub struct HostFrom { count: u32 }\n#[atomic_delegates]\nimpl HostFrom { pub fn go(&self) {} }\n",
            )
            .unwrap(),
        );
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        let body = violations
            .iter()
            .find(|d| d.message.contains("mtds/host_from/go.rs"))
            .expect("missing-body diagnostic for companion shell");
        assert!(body.message.contains("missing"));
        assert!(body.message.contains("host_from::go"));
    }

    #[test]
    fn test_usage_companion_body_is_accepted() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("terms/host.rs"),
            syn::parse_str(
                "pub struct Host { count: u32 }\npub struct HostFrom { count: u32 }\n#[atomic_delegates]\nimpl HostFrom { pub fn go(&self) {} }\n",
            )
            .unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("host_from/go.rs"),
            syn::parse_str(
                "pub fn go(host: &mut HostFrom) {\n    let n = host.count;\n    host.count = n + 1;\n}\n#[cfg(test)] mod tests { #[test] fn test_usage() {} }\n",
            )
            .unwrap(),
        );
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        assert!(
            !violations
                .iter()
                .any(|d| d.message.contains("host_from/go.rs")),
            "companion body was reported: {violations:?}"
        );
    }

    #[test]
    fn test_usage_companion_one_liner_demands_inline() {
        let dir = tempfile::tempdir().unwrap();
        let host = "pub struct Host { count: u32 }\npub struct HostFrom { count: u32 }\n#[atomic_delegates]\nimpl HostFrom { pub fn go(&self) {} }\n";
        let go = "pub fn go(host: &mut HostFrom) { host.reset() }\n#[cfg(test)] mod tests { #[test] fn test_usage() {} }\n";
        std::fs::create_dir_all(dir.path().join("terms")).unwrap();
        std::fs::write(dir.path().join("terms/host.rs"), host).unwrap();
        std::fs::create_dir_all(dir.path().join("methods/host_from")).unwrap();
        std::fs::write(dir.path().join("methods/host_from/go.rs"), go).unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().to_path_buf(),
            methods_dir: Some(dir.path().join("methods")),
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("terms/host.rs"),
            syn::parse_str(host).unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("host_from/go.rs"),
            syn::parse_str(go).unwrap(),
        );
        project.fill_rustfmt_answers().unwrap();
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        assert!(
            violations.iter().any(|d| {
                d.message.contains("body is a one-liner") && d.message.contains("host_from/go.rs")
            }),
            "expected inline diagnostic for companion shell, got {violations:?}"
        );
    }

    #[test]
    fn test_usage_sync_methods_writes_companion_index_entries() {
        let dir = tempfile::tempdir().unwrap();
        let methods_dir = dir.path().join("mtds");
        std::fs::create_dir_all(&methods_dir).unwrap();
        let mut project = Project {
            root: dir.path().to_path_buf(),
            methods_dir: Some(methods_dir.clone()),
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("terms/host.rs"),
            syn::parse_str(
                "pub struct Host { count: u32 }\npub struct HostFrom { count: u32 }\n#[atomic_delegates]\nimpl HostFrom { pub fn go(&self) {} }\n",
            )
            .unwrap(),
        );
        project.sync_methods().unwrap();
        let root_index = std::fs::read_to_string(methods_dir.join("mod.rs")).unwrap();
        let type_index = std::fs::read_to_string(methods_dir.join("host_from/mod.rs")).unwrap();
        assert!(root_index.contains("pub mod host_from;"));
        assert!(type_index.contains("mod go;"));
        assert!(type_index.contains("pub use go::go;"));
    }

    #[test]
    fn test_usage_multi_root_companion_body_is_accepted() {
        let dir = tempfile::tempdir().unwrap();
        let methods_dir = dir.path().join("mtds");
        std::fs::create_dir_all(&methods_dir).unwrap();
        let host = "pub struct Host { count: u32 }\npub struct HostFrom { count: u32 }\n#[atomic_delegates]\nimpl HostFrom { pub fn go(&self) {} }\n";
        let go = "pub fn go(host: &mut HostFrom) {\n    let n = host.count;\n    host.count = n + 1;\n}\n#[cfg(test)] mod tests { #[test] fn test_usage() {} }\n";
        let glue = "#[path = \"src/mod.rs\"]\nmod src_root;\npub use src_root::*;\n#[path = \"ui/mod.rs\"]\nmod ui_root;\npub use ui_root::*;\n";
        let mut project = Project {
            root: dir.path().to_path_buf(),
            src_dir: dir.path().join("src"),
            extra_src_dirs: vec![dir.path().join("ui")],
            layout_roots: vec![PathBuf::from("src"), PathBuf::from("ui")],
            methods_dir: Some(methods_dir.clone()),
            ..Project::default()
        };
        project.parsed_files.insert(
            PathBuf::from("terms/host.rs"),
            syn::parse_str(host).unwrap(),
        );
        for (rel, content) in [
            ("src/host_from/go.rs", go),
            ("src/host_from/mod.rs", "mod go;\npub use go::go;\n"),
            ("src/mod.rs", "pub mod host_from;\n"),
            ("ui/mod.rs", ""),
            ("mod.rs", glue),
        ] {
            let absolute_path = methods_dir.join(rel);
            std::fs::create_dir_all(absolute_path.parent().unwrap()).unwrap();
            std::fs::write(&absolute_path, content).unwrap();
            project.methods_entries.push(Entry {
                relative_path: PathBuf::from(rel),
                absolute_path,
                kind: EntryKind::File,
            });
            project
                .methods_parsed_files
                .insert(PathBuf::from(rel), syn::parse_str(content).unwrap());
        }
        let violations = methods_layout_rule_check(&MtdsLayout, &project);
        assert!(
            violations.is_empty(),
            "companion body was reported: {violations:?}"
        );
    }
}
