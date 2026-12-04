use lele_lint::ItemMarker;
use lele_lint::Project;
use lele_lint::RuleViolation;

use crate::rules;

pub fn rule_check(
    _rule: &rules::gpui_preview_routing::GpuiPreviewRouting,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for source in project.sources() {
        let mut pending: Vec<(&syn::Item, bool)> =
            source.file.items.iter().map(|item| (item, true)).collect();
        while let Some((item, in_test_module)) = pending.pop() {
            match item {
                syn::Item::Fn(function) => {
                    let name = function.sig.ident.to_string();
                    if !(name.ends_with("_ui_png_preview") || name.ends_with("_ui_mp4_preview")) {
                        continue;
                    }
                    let markers: Vec<ItemMarker<'_>> =
                        function.attrs.iter().map(ItemMarker).collect();
                    let mut problems = Vec::new();
                    if !in_test_module {
                        problems.push("not inside a `#[cfg(test)]` module");
                    }
                    let has_plain_test = markers
                        .iter()
                        .any(|attr| attr.is_test() && !attr.is_tokio_test());
                    if !has_plain_test {
                        problems.push("no plain `#[test]`");
                    }
                    if markers.iter().any(|attr| attr.is_tokio_test()) {
                        problems.push("#[tokio::test]");
                    }
                    if markers.iter().any(|attr| attr.is_rstest()) {
                        problems.push("#[rstest]");
                    }
                    if markers.iter().any(|attr| attr.is_named("ignore")) {
                        problems.push("#[ignore]");
                    }
                    if function.sig.asyncness.is_some() {
                        problems.push("async");
                    }
                    if !function.sig.inputs.is_empty() {
                        problems.push("takes arguments");
                    }
                    if problems.is_empty() {
                        continue;
                    }
                    violations.push(RuleViolation::from_site(
                        project.absolute_path(source.origin, source.relative_path),
                        function.sig.ident.span().start().line,
                        0,
                        rules::gpui_preview_routing::GpuiPreviewRouting::CODE,
                        format!(
                            "preview fn `{name}` must be a plain #[test] ({})",
                            problems.join(", ")
                        ),
                    ));
                }
                syn::Item::Mod(module) => {
                    if let Some((_, content)) = &module.content {
                        let is_test_module = module
                            .attrs
                            .iter()
                            .any(|attr| ItemMarker(attr).is_cfg_test());
                        pending.extend(
                            content
                                .iter()
                                .map(|item| (item, in_test_module && is_test_module)),
                        );
                    }
                }
                _ => {}
            }
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Project;

    use super::rule_check;
    use crate::rules;

    #[test]
    fn test_usage() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/zone_row.rs"),
            syn::parse_str(
                "#[cfg(test)] mod tests {
                     #[tokio::test]
                     async fn zone_row_ui_png_preview() {}
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_preview_routing::GpuiPreviewRouting, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(
            violations[0].code,
            rules::gpui_preview_routing::GpuiPreviewRouting::CODE
        );
        assert!(violations[0].message.contains("zone_row_ui_png_preview"));
        assert!(violations[0].message.contains("#[tokio::test]"));
        assert!(violations[0].message.contains("async"));
    }

    #[test]
    fn test_plain_test_preview_is_clean() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/zone_row.rs"),
            syn::parse_str(
                "#[cfg(test)] mod tests {
                     #[test]
                     fn zone_row_ui_png_preview() {}
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_preview_routing::GpuiPreviewRouting, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_missing_attr_and_non_test_module_are_reported() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/zone_row.rs"),
            syn::parse_str(
                "fn zone_row_ui_png_preview() {}
                 mod helpers {
                     #[test]
                     fn zone_row_ui_mp4_preview() {}
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_preview_routing::GpuiPreviewRouting, &project);
        assert_eq!(violations.len(), 2);
        assert!(
            violations
                .iter()
                .any(|violation| violation.message.contains("no plain `#[test]`"))
        );
        assert!(violations.iter().any(|violation| {
            violation
                .message
                .contains("not inside a `#[cfg(test)]` module")
        }));
    }

    #[test]
    fn test_ignore_rstest_and_arguments_are_reported() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/zone_row.rs"),
            syn::parse_str(
                "#[cfg(test)] mod tests {
                     #[test]
                     #[ignore]
                     fn zone_row_ui_png_preview() {}
                     #[rstest]
                     fn zone_row_ui_mp4_preview() {}
                     #[test]
                     fn arg_ui_png_preview(x: u8) {}
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_preview_routing::GpuiPreviewRouting, &project);
        assert_eq!(violations.len(), 3);
        assert!(
            violations
                .iter()
                .any(|violation| violation.message.contains("#[ignore]"))
        );
        assert!(
            violations
                .iter()
                .any(|violation| violation.message.contains("#[rstest]"))
        );
        assert!(
            violations
                .iter()
                .any(|violation| violation.message.contains("takes arguments"))
        );
    }
}
