use derive_more::Deref;

#[derive(Deref)]
pub struct Other(pub u32);

#[rustfmt::skip]
impl Other {
    pub fn doubled(&self) -> u32 { **self * 2 }
}
