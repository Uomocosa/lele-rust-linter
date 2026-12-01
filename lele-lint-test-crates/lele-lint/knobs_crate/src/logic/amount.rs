use derive_more::Deref;

/// A plain amount.
#[derive(Deref)]
pub struct Amount(pub u32);

#[rustfmt::skip]
impl Amount {
    pub fn doubled(&self) -> u32 { **self * 2 }
}
