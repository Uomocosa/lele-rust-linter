use derive_more::Deref;

#[derive(Deref)]
pub struct Orphan(pub u8);

#[rustfmt::skip]
impl Orphan {
    pub fn value(&self) -> u8 { **self }
}

#[cfg(test)]
mod tests {
    use super::Orphan;

    #[test]
    fn test_usage() {
        assert_eq!(Orphan(4).value(), 4);
    }
}
