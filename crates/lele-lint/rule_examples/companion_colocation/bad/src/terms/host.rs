use derive_more::Deref;

use crate::terms;

pub struct Host {
    alpha: Alpha,
    beta: Beta,
    stray: Stray,
    orphan: terms::Orphan,
}

#[derive(Deref)]
pub struct Beta(pub u8);

#[derive(Deref)]
pub struct Alpha(pub u8);

#[derive(Deref)]
pub struct Stray(pub u8);

#[rustfmt::skip]
impl Host {
    pub fn alpha_value(&self) -> u8 { self.alpha.value() }
}

#[rustfmt::skip]
impl Beta {
    pub fn value(&self) -> u8 { **self }
}

#[rustfmt::skip]
impl Alpha {
    pub fn value(&self) -> u8 { **self }
}

#[rustfmt::skip]
impl Stray {
    pub fn value(&self) -> u8 { **self }
}

#[cfg(test)]
mod tests {
    use super::Alpha;
    use super::Beta;
    use super::Host;
    use super::Stray;
    use crate::terms;

    #[test]
    fn test_usage() {
        let host = Host {
            alpha: Alpha(1),
            beta: Beta(2),
            stray: Stray(3),
            orphan: terms::Orphan(4),
        };
        assert_eq!(host.alpha_value(), 1);
        assert_eq!(host.beta.value(), 2);
        assert_eq!(host.stray.value(), 3);
    }
}
