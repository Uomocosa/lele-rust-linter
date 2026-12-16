use crate::RuleAlias;

/// Old rule names accepted in `lele.toml` tables until the next release.
pub const RULE_ALIASES: &[RuleAlias] = &[
    RuleAlias {
        namespace: "lint",
        old: "method_file_co_location",
        new: None,
        removed_code: Some("LELECORE003"),
    },
    RuleAlias {
        namespace: "lint",
        old: "atomic_delegates",
        new: Some("mtds"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "methods_layout",
        new: Some("mtds"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "methods_are_delegates",
        new: Some("mtds"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "method_visibility",
        new: Some("mtds"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "delegate_macro",
        new: Some("mtds"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "inline_trait_methods",
        new: Some("mtds"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "no_dunder_tests",
        new: Some("no_tests_in_plain_data"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "clippy_config_cargo",
        new: Some("clippy_config"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "clippy_config_clippy",
        new: Some("clippy_config"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "no_stringified_errors",
        new: Some("errors"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "error_message_omits_source",
        new: Some("errors"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "no_stuttered_type",
        new: Some("no_stutter"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "no_stuttered_path",
        new: Some("no_stutter"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "conversion_is_from",
        new: Some("constructors"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "constructor_naming",
        new: Some("constructors"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "constructor_no_skip",
        new: Some("constructors"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "domain_import",
        new: Some("imports"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "no_super_imports",
        new: Some("imports"),
        removed_code: None,
    },
    RuleAlias {
        namespace: "lint",
        old: "no_crate_paths",
        new: Some("imports"),
        removed_code: None,
    },
];
