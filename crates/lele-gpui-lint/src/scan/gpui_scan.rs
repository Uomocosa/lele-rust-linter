use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;
use lele_lint::Project;

use crate::scan;

#[derive(Clone, Deref)]
pub struct GpuiScan<'a>(pub &'a Project);

#[rustfmt::skip]
impl<'a> From<&'a Project> for GpuiScan<'a> {
    fn from(project: &'a Project) -> Self { Self(project) }
}

#[atomic_delegates]
impl GpuiScan<'_> {
    pub fn render_surfaces(&self) -> Vec<scan::RenderSurface> {}
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use lele_lint::Project;

    use super::GpuiScan;

    #[test]
    fn test_usage() {
        let mut project = Project::default();
        project.parsed_files.insert(
            PathBuf::from("views/board_view.rs"),
            syn::parse_str("struct BoardView; impl Render for BoardView {}").unwrap(),
        );
        let surfaces = GpuiScan::from(&project).render_surfaces();
        assert_eq!(surfaces.len(), 1);
        assert_eq!(surfaces[0].type_name, "BoardView");
        assert!(!surfaces[0].is_production_reachable);
        let empty = GpuiScan(&Project::default()).render_surfaces();
        assert!(empty.is_empty());
    }
}
