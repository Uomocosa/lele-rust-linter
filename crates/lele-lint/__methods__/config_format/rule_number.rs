use crate::Error;

pub fn rule_number(code: &str) -> Result<u32, Error> {
    code.trim_start_matches(|ch: char| !ch.is_ascii_digit())
        .parse::<u32>()
        .map_err(|_| Error::BadRuleCode {
            code: code.to_owned(),
        })
}

#[cfg(test)]
mod tests {
    use super::rule_number;
    use crate::Error;

    #[test]
    fn test_usage() {
        assert_eq!(rule_number("LELECORE001").unwrap(), 1);
        assert_eq!(rule_number("LELE016").unwrap(), 16);
        assert_eq!(rule_number("VRDG007").unwrap(), 7);
        assert!(matches!(
            rule_number("LELE"),
            Err(Error::BadRuleCode { code }) if code == "LELE"
        ));
    }
}
