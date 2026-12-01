use derive_more::Deref;

use crate::terms;

pub struct Other {
    stray: terms::Stray,
}

#[rustfmt::skip]
impl Other {
    pub fn stray_value(&self) -> u8 { self.stray.value() }
}

#[cfg(test)]
mod tests {
    use super::Other;
    use crate::terms;

    #[test]
    fn test_usage() {
        let other = Other {
            stray: terms::Stray(3),
        };
        assert_eq!(other.stray_value(), 3);
    }
}
