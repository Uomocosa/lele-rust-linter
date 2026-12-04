use lele_lint::Origin;
use lele_lint::Project;
use lele_lint::RuleViolation;

use crate::rules;
use crate::scan;

pub fn rule_check(
    _rule: &rules::gpui_animation_mp4::GpuiAnimationMp4,
    project: &Project,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for surface in scan::GpuiScan::from(project).render_surfaces() {
        if !surface.is_production_reachable
            || surface.animation_signals.is_empty()
            || surface.preview_kinds.contains(&scan::PreviewKind::Mp4)
        {
            continue;
        }
        violations.push(RuleViolation::from_site(
            project.absolute_path(Origin::Src, &surface.relative_path),
            surface.line,
            0,
            rules::gpui_animation_mp4::GpuiAnimationMp4::CODE,
            format!(
                "render type `{}` drives animation ({}) but has no `*_ui_mp4_preview` test",
                surface.type_name,
                surface.animation_signals.join(", "),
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
            PathBuf::from("views/animated_banner.rs"),
            syn::parse_str(
                "pub struct AnimatedBanner { duration: u32 }
                 impl RenderOnce for AnimatedBanner {
                     fn render_once(self) { let _ = self.with_animation(self.duration); }
                 }
                 pub fn build_banner() -> AnimatedBanner { AnimatedBanner { duration: 1 } }
                 #[cfg(test)] mod tests {
                     #[test] fn animated_banner_ui_png_preview() {}
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_animation_mp4::GpuiAnimationMp4, &project);
        assert_eq!(violations.len(), 1);
        assert_eq!(
            violations[0].code,
            rules::gpui_animation_mp4::GpuiAnimationMp4::CODE
        );
        assert!(violations[0].message.contains("AnimatedBanner"));
        assert!(violations[0].message.contains("with_animation"));
    }

    #[test]
    fn test_mp4_preview_satisfies_the_rule() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/animated_banner.rs"),
            syn::parse_str(
                "pub struct AnimatedBanner { duration: u32 }
                 impl RenderOnce for AnimatedBanner {
                     fn render_once(self) { let _ = self.with_animation(self.duration); }
                 }
                 pub fn build_banner() -> AnimatedBanner { AnimatedBanner { duration: 1 } }
                 #[cfg(test)] mod tests {
                     #[test] fn animated_banner_ui_png_preview() {}
                     #[test] fn animated_banner_ui_mp4_preview() {}
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_animation_mp4::GpuiAnimationMp4, &project);
        assert!(violations.is_empty());
    }

    #[test]
    fn test_delegate_body_animation_reports_at_impl_line() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/animated_banner.rs"),
            syn::parse_str(
                "pub struct AnimatedBanner { duration: u32 }
                 #[atomic_delegates]
                 impl RenderOnce for AnimatedBanner { fn render(self) {} }
                 pub fn build_banner() -> AnimatedBanner { AnimatedBanner { duration: 1 } }
                 #[cfg(test)] mod tests {
                     #[test] fn animated_banner_ui_png_preview() {}
                 }",
            )
            .unwrap(),
        );
        project.methods_parsed_files.insert(
            PathBuf::from("animated_banner/render_once_render.rs"),
            syn::parse_str(
                "pub fn render_once_render(view: AnimatedBanner) { let _ = view.with_animation(1); }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_animation_mp4::GpuiAnimationMp4, &project);
        assert_eq!(violations.len(), 1);
        assert!(violations[0].file.ends_with("views/animated_banner.rs"));
        assert!(matches!(
            violations[0].location,
            lele_lint::Location::Site { line: 3, .. }
        ));
        assert!(violations[0].message.contains("with_animation"));
    }

    #[test]
    fn test_unreachable_render_type_is_ignored() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/animated_banner.rs"),
            syn::parse_str(
                "pub struct AnimatedBanner;
                 impl RenderOnce for AnimatedBanner {
                     fn render_once(self) { let _ = self.with_animation(1); }
                 }",
            )
            .unwrap(),
        );
        let violations = rule_check(&rules::gpui_animation_mp4::GpuiAnimationMp4, &project);
        assert!(violations.is_empty());
    }
}
