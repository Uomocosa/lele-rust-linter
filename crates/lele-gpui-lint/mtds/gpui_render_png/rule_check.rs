use lele_lint::Origin;
use lele_lint::Project;
use lele_lint::RuleViolation;

use crate::rules;
use crate::scan;

pub fn rule_check(
    _rule: &rules::gpui_render_png::GpuiRenderPng,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for surface in scan::GpuiScan::from(project).render_surfaces() {
        if !surface.is_production_reachable
            || surface.preview_kinds.contains(&scan::PreviewKind::Png)
        {
            continue;
        }
        violations.push(RuleViolation::from_site(
            project.absolute_path(Origin::Src, &surface.relative_path),
            surface.line,
            0,
            rules::gpui_render_png::GpuiRenderPng::CODE,
            format!(
                "render type `{}` is reachable from production but has no `*_ui_png_preview` test",
                surface.type_name
            ),
        ));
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
            PathBuf::from("views/board_view.rs"),
            syn::parse_str(
                "pub struct BoardView { active: bool }
                 impl Render for BoardView {}
                 pub fn build() { let _ = BoardView { active: true }; }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_render_png::GpuiRenderPng, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(
            violations[0].code,
            rules::gpui_render_png::GpuiRenderPng::CODE
        );
        assert!(violations[0].message.contains("BoardView"));
    }

    #[test]
    fn test_png_preview_satisfies_the_rule() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/board_view.rs"),
            syn::parse_str(
                "pub struct BoardView { active: bool }
                 impl Render for BoardView {}
                 pub fn build() { let _ = BoardView { active: true }; }
                 #[cfg(test)] mod tests {
                     #[test] fn board_view_ui_png_preview() {}
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_render_png::GpuiRenderPng, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_unreachable_render_type_is_ignored() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/board_view.rs"),
            syn::parse_str("pub struct BoardView; impl Render for BoardView {}").unwrap(),
        );
        let violations = rule_check(&rules::gpui_render_png::GpuiRenderPng, &project);
        assert!(violations.is_empty());
    }
}
