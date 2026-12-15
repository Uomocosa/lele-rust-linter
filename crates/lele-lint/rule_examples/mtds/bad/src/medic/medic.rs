use atomic_delegate_macros::atomic_delegates;

pub struct Medic {
    pub health: u32,
}

#[atomic_delegates]
impl Medic {
    pub fn heal(&mut self, amount: u32) {}
}
