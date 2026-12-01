use derive_more::Deref;

#[derive(Deref)]
pub struct Amount(pub u32);

#[cfg(test)]
mod tests {
    use super::Amount;

    #[test]
    fn mirrors_amount() {
        assert_eq!(*Amount(1), 1);
    }
}
