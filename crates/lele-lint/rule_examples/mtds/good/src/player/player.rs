use atomic_delegate_macros::atomic_delegates;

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
        Self {
            name: "a_very_long_player_name_that_forces_multiline_formatting".to_string(),
            health: health.clamp(1, 100),
        }
    }
}

#[atomic_delegates]
impl Player {
    pub fn heal(&mut self, amount: u32) {}
}

#[rustfmt::skip]
impl Player {
    pub fn is_alive(&self) -> bool { self.health > 0 }
}

impl Player {
    pub fn status(&self) -> &'static str {
        match self.health {
            0 => "down",
            _ => "up",
        }
    }
    pub fn label(&self) -> String {
        let prefix = "player";
        format!("{prefix}: {}", self.name)
    }
}

#[rustfmt::skip]
impl Player {
    pub(crate) fn capped(health: u32) -> u32 { health.min(100) }
}

#[cfg(test)]
mod tests {
    use crate::player;

    #[test]
    fn test_usage() {
        let mut player = player::Player::new(50);
        player.heal(5);
        assert_eq!(player.health, 55);
        assert!(player.is_alive());
        assert_eq!(player.status(), "up");
    }
}
