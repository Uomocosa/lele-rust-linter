use lele_lint::Origin;
use lele_lint::Project;
use lele_lint::RuleViolation;

use crate::rules;
use crate::scan;

pub fn rule_check(
    _rule: &rules::gpui_state_preview::GpuiStatePreview,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for surface in scan::GpuiScan::from(project).render_surfaces() {
        if !surface.is_production_reachable
            || surface.style_signals.is_empty()
            || (surface.preview_kinds.contains(&scan::PreviewKind::Png) && surface.state_count >= 2)
        {
            continue;
        }
        violations.push(RuleViolation::from_site(
            project.absolute_path(Origin::Src, &surface.relative_path),
            surface.line,
            0,
            rules::gpui_state_preview::GpuiStatePreview::CODE,
            format!(
                "render type `{}` styles by state ({}) but its PNG preview builds {} states",
                surface.type_name,
                surface.style_signals.join(", "),
                surface.state_count,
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
            PathBuf::from("views/player_area.rs"),
            syn::parse_str(
                "pub struct PlayerArea { is_active: bool }
                 impl Render for PlayerArea {
                     fn render(&self) { if self.is_active { let _ = self.bg(1); } }
                 }
                 pub fn build_player_area() -> PlayerArea { PlayerArea { is_active: true } }
                 #[cfg(test)] mod tests {
                     #[test] fn player_area_ui_png_preview() {
                         let _ = PlayerArea { is_active: true };
                     }
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_state_preview::GpuiStatePreview, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(
            violations[0].code,
            rules::gpui_state_preview::GpuiStatePreview::CODE
        );
        assert!(violations[0].message.contains("PlayerArea"));
        assert!(violations[0].message.contains("bg"));
    }

    #[test]
    fn test_two_states_satisfy_the_rule() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/player_area.rs"),
            syn::parse_str(
                "pub struct PlayerArea { is_active: bool }
                 impl Render for PlayerArea {
                     fn render(&self) { if self.is_active { let _ = self.bg(1); } }
                 }
                 pub fn build_player_area() -> PlayerArea { PlayerArea { is_active: true } }
                 #[cfg(test)] mod tests {
                     #[test] fn player_area_ui_png_preview() {
                         let _ = PlayerArea { is_active: true };
                         let _ = PlayerArea { is_active: false };
                     }
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_state_preview::GpuiStatePreview, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_without_a_style_branch_is_ignored() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/count_stack.rs"),
            syn::parse_str(
                "pub struct CountStack { count: u32 }
                 impl Render for CountStack {
                     fn render(&self) { let _ = self.bg(self.count); }
                 }
                 pub fn build_stack() -> CountStack { CountStack { count: 0 } }
                 #[cfg(test)] mod tests {
                     #[test] fn count_stack_ui_png_preview() {
                         let _ = CountStack { count: 0 };
                     }
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_state_preview::GpuiStatePreview, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_delegate_body_style_signal_reports_at_impl_line() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/player_area.rs"),
            syn::parse_str(
                "pub struct PlayerArea { is_active: bool }
                 #[atomic_delegates]
                 impl Render for PlayerArea { fn render(&self) {} }
                 pub fn build_player_area() -> PlayerArea { PlayerArea { is_active: true } }
                 #[cfg(test)] mod tests {
                     #[test] fn player_area_ui_png_preview() {
                         let _ = PlayerArea { is_active: true };
                     }
                 }",
            )
            .unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("player_area/render_render.rs"),
            syn::parse_str(
                "pub fn render_render(view: PlayerArea) {
                     if view.is_active { let _ = view.bg(1); }
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_state_preview::GpuiStatePreview, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].file.ends_with("views/player_area.rs"));
        assert!(violations[0].message.contains("bg"));
    }
}
