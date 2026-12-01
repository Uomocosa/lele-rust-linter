use derive_more::Deref;

/// A counted thing.
#[derive(Deref)]
pub struct Count(pub u32);

impl Count {
    pub fn doubled(&self) -> u32 {
        if **self > 100 {
            200
        } else {
            **self * 2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Count;

    #[test]
    fn test_usage() {
        assert_eq!(Count(21).doubled(), 42);
    }
}
