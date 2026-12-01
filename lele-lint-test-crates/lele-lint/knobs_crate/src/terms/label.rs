use derive_more::Deref;

#[derive(Deref)]
pub struct Label(pub String);

#[cfg(test)]
mod tests {
    use super::Label;

    #[test]
    fn mirrors_label() {
        assert_eq!(*Label(String::from("a")), "a");
    }
}
