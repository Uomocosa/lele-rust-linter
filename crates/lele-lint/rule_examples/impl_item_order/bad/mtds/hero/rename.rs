use crate::hero;

pub fn rename(player: &mut hero::Hero, name: String) {
    if name.trim().is_empty() {
        return;
    }
    player.name = name.trim().to_string();
}

#[cfg(test)]
mod tests {
    use crate::hero;

    #[test]
    fn test_usage() {
        let mut player = hero::Hero {
            name: String::new(),
            health: 10,
        };
        rename(&mut player, "  ada  ".to_string());
        assert_eq!(player.name, "ada");
    }
}
