use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use derive_more::DerefMut;
use lele_lint::ErrorFormat;
use lele_lint::Linter;
use lele_lint::traits::Rule;

#[derive(Deref, DerefMut)]
pub struct GpuiLinter(pub Linter);

impl Default for GpuiLinter {
    fn default() -> Self {
        Self::from(ErrorFormat::Clippy)
    }
}

#[atomic_delegates]
impl From<ErrorFormat> for GpuiLinter {
    fn from(error_format: ErrorFormat) -> Self {}
}

#[atomic_delegates]
impl GpuiLinter {
    pub fn gpui_rules() -> Vec<Box<dyn Rule>> {}
    pub fn skill_markdown(&self) -> String {}
}

#[cfg(test)]
mod tests {
    use super::GpuiLinter;

    #[test]
    fn test_usage() {
        let linter = GpuiLinter::default();
        assert_eq!(linter.rules.len(), 4);
        assert!(
            linter
                .rules
                .iter()
                .any(|rule| rule.name() == "gpui_render_png")
        );
        assert!(
            linter
                .rules
                .iter()
                .any(|rule| rule.name() == "gpui_animation_mp4")
        );
        assert!(
            linter
                .rules
                .iter()
                .any(|rule| rule.name() == "gpui_state_preview")
        );
        assert!(
            linter
                .rules
                .iter()
                .any(|rule| rule.name() == "gpui_preview_routing")
        );
        assert!(linter.skill_markdown().contains("name: gpui-ui-preview"));
    }
}
