use crate::hero;

pub fn heal(player: &mut hero::Hero, amount: u32) {
    if player.health == 0 {
        return;
    }
    player.health = player.health.saturating_add(amount).min(100);
}

#[cfg(test)]
mod tests {
    use super::heal;
    use crate::hero::Hero;

    #[test]
    fn test_usage() {
        let mut player = Hero {
            name: String::new(),
            health: 10,
        };
        heal(&mut player, 5);
        assert_eq!(player.health, 15);
    }
}
