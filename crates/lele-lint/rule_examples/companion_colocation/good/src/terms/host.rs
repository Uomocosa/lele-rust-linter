use derive_more::Deref;

use crate::terms;

#[derive(Deref)]
pub struct Host(pub terms::Shared);

#[rustfmt::skip]
impl Host {
    pub fn shared_value(&self) -> u8 { self.value() }
}

#[cfg(test)]
mod tests {
    use super::Host;
    use crate::terms;

    #[test]
    fn test_usage() {
        let host = Host(terms::Shared(1));
        assert_eq!(host.shared_value(), 1);
    }
}
