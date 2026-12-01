use derive_more::Deref;

use crate::terms;

#[derive(Deref)]
pub struct Other(pub terms::Stray);

#[rustfmt::skip]
impl Other {
    pub fn stray_value(&self) -> u8 { self.value() }
}

#[cfg(test)]
mod tests {
    use super::Other;
    use crate::terms;

    #[test]
    fn test_usage() {
        let other = Other(terms::Stray(3));
        assert_eq!(other.stray_value(), 3);
    }
}
