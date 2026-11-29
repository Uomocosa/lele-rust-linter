use std::path::PathBuf;

use crate::scan;

pub struct RenderSurface {
    pub relative_path: PathBuf,
    pub line: usize,
    pub type_name: String,
    pub owner: String,
    pub preview_kinds: Vec<scan::PreviewKind>,
    pub animation_signals: Vec<String>,
    pub style_signals: Vec<String>,
    pub state_count: usize,
    pub is_production_reachable: bool,
}
