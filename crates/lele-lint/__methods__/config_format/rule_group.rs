use crate::RuleGroup;

pub fn rule_group(code: &str) -> RuleGroup {
    if code.starts_with("LELECORE") {
        return RuleGroup::LeleCore;
    }
    if code.starts_with("LELETEST") {
        return RuleGroup::LeleTest;
    }
    if code.starts_with("LELEBEVYTEST") {
        return RuleGroup::BevyTest;
    }
    if code.starts_with("LELEBEVY") {
        return RuleGroup::Bevy;
    }
    if code.starts_with("LELE") {
        return RuleGroup::Lele;
    }
    RuleGroup::Local
}

#[cfg(test)]
mod tests {
    use super::rule_group;
    use crate::RuleGroup;

    #[test]
    fn test_usage() {
        assert_eq!(rule_group("LELECORE001"), RuleGroup::LeleCore);
        assert_eq!(rule_group("LELE016"), RuleGroup::Lele);
        assert_eq!(rule_group("LELETEST003"), RuleGroup::LeleTest);
        assert_eq!(rule_group("LELEBEVY001"), RuleGroup::Bevy);
        assert_eq!(rule_group("LELEBEVYTEST001"), RuleGroup::BevyTest);
        assert_eq!(rule_group("VRDG007"), RuleGroup::Local);
    }
}
