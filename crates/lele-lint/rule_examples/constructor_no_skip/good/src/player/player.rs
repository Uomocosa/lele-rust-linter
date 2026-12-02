pub struct Player {
    pub name: String,
    pub health: u32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            name: String::new(),
            health: 100,
        }
    }
}

impl Player {
    pub fn new(health: u32) -> Self {
        let bounded = health.clamp(1, 100);
        let name = String::from("player");
        let labelled = format!("{name}-{bounded}");
        let trimmed = labelled.trim().to_string();
        Self {
            name: trimmed,
            health: bounded,
        }
    }
}

#[rustfmt::skip]
impl Player {
    pub fn is_alive(&self) -> bool { self.health > 0 }
}

#[cfg(test)]
mod tests {
    use crate::player;

    #[test]
    fn test_usage() {
        let player = player::Player::new(50);
        assert_eq!(player.health, 50);
        assert!(player.is_alive());
    }
}
