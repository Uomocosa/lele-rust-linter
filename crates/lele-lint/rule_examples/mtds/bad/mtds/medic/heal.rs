pub fn heal(medic: &mut Medic, amount: u32) {
    if medic.health == 0 {
        return;
    }
    medic.health = capped(medic.health.saturating_add(amount));
}

fn capped(health: u32) -> u32 {
    health.min(100)
}
