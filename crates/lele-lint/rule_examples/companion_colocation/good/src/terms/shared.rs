use derive_more::Deref;

#[derive(Deref)]
pub struct Shared(pub u8);

#[rustfmt::skip]
impl Shared {
    pub fn value(&self) -> u8 { **self }
}

#[cfg(test)]
mod tests {
    use super::Shared;

    #[test]
    fn test_usage() {
        assert_eq!(Shared(1).value(), 1);
    }
}
