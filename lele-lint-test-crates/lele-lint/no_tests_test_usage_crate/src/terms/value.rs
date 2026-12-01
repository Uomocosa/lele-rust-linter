use derive_more::Deref;

#[derive(Deref)]
pub struct Value(pub u32);

#[rustfmt::skip]
impl Value {
    pub fn doubled(&self) -> u32 { **self * 2 }
}
