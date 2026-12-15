use atomic_delegate_macros::atomic_delegates;

pub struct Hero {
    pub name: String,
    pub health: u32,
}

impl Default for Hero {
    fn default() -> Self {
        Self {
            name: String::new(),
            health: 100,
        }
    }
}

impl Hero {
    pub fn new(name: String, health: u32) -> Self {
        Self {
            name: format!("{name}_with_a_long_suffix_for_multiline_layout"),
            health: health.clamp(1, 100),
        }
    }
}

#[atomic_delegates]
impl Hero {
    pub fn from_save(name: String, health: u32) -> Self {}
}

#[atomic_delegates]
impl Hero {
    pub fn heal(&mut self, amount: u32) {}
    pub fn rename(&mut self, name: String) {}
}

#[cfg(test)]
mod tests {
    use crate::hero;

    #[test]
    fn test_usage() {
        let mut player = hero::Hero::new("ada".to_string(), 50);
        player.heal(5);
        assert_eq!(player.health, 55);
        let restored = hero::Hero::from_save("eve".to_string(), 250);
        assert_eq!(restored.health, 100);
    }
}
