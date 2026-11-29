pub struct BoardView {
    active: bool,
}

impl Render for BoardView {
    fn render(&self) {
        let _ = self.active;
    }
}

pub fn build_view() -> BoardView {
    BoardView { active: true }
}
