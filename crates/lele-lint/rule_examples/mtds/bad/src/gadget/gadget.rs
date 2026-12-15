use atomic_delegate_macros::atomic_delegates;

pub struct Gadget {
    pub count: u32,
}

#[atomic_delegates]
impl Gadget {
    pub fn spin(&mut self) {}
}
