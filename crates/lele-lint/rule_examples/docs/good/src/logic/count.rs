use derive_more::Deref;

/// A counted thing.
#[derive(Deref)]
pub struct Count(pub u32);

#[rustfmt::skip]
impl Count {
    pub fn doubled(&self) -> u32 { **self * 2 }
}

#[cfg(test)]
mod tests {
    use super::Count;

    #[test]
    fn test_usage() {
        assert_eq!(Count(21).doubled(), 42);
    }
}
