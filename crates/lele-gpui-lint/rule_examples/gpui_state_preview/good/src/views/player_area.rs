pub struct PlayerArea {
    is_active: bool,
}

impl Render for PlayerArea {
    fn render(&self) {
        if self.is_active {
            let _ = self.bg(1);
        }
    }
}

pub fn build_player_area() -> PlayerArea {
    PlayerArea { is_active: true }
}

#[cfg(test)]
mod tests {
    #[test]
    fn player_area_ui_png_preview() {
        let _ = PlayerArea { is_active: true };
        let _ = PlayerArea { is_active: false };
    }
}
