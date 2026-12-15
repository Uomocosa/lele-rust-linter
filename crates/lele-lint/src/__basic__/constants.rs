use crate::RuleAlias;

/// Old rule names accepted in `lele.toml` tables until the next release.
pub const RULE_ALIASES: &[RuleAlias] = &[RuleAlias {
    namespace: "lint",
    old: "method_file_co_location",
    new: None,
    removed_code: Some("LELECORE003"),
}];
