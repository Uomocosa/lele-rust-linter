use derive_more::Deref;

use crate::terms;

pub struct Host {
    shared: terms::Shared,
    label: Label,
}

#[derive(Deref)]
pub struct Label(pub u8);

#[rustfmt::skip]
impl Host {
    pub fn shared_value(&self) -> u8 { self.shared.value() }
}

#[rustfmt::skip]
impl Label {
    pub fn value(&self) -> u8 { **self }
}

#[cfg(test)]
mod tests {
    use super::Host;
    use super::Label;
    use crate::terms;

    #[test]
    fn test_usage() {
        let host = Host {
            shared: terms::Shared(1),
            label: Label(2),
        };
        assert_eq!(host.shared_value(), 1);
        assert_eq!(host.label.value(), 2);
    }
}
