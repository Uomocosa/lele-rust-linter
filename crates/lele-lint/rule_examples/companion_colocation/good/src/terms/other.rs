use derive_more::Deref;

use crate::terms;

#[derive(Deref)]
pub struct Other(pub terms::Shared);

#[rustfmt::skip]
impl Other {
    pub fn shared_value(&self) -> u8 { self.value() }
}

#[cfg(test)]
mod tests {
    use super::Other;
    use crate::terms;

    #[test]
    fn test_usage() {
        let other = Other(terms::Shared(2));
        assert_eq!(other.shared_value(), 2);
    }
}
