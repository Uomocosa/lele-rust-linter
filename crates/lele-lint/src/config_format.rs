use atomic_delegate_macros::atomic_delegates;

use crate::Error;
use crate::RuleGroup;
use crate::RuleOrderKey;

pub struct ConfigFormat;

#[atomic_delegates]
impl ConfigFormat {
    pub fn rule_group(code: &str) -> RuleGroup {}
    pub fn rule_number(code: &str) -> Result<u32, Error> {}
    pub fn code_from_comment(table: &toml_edit::Table) -> Option<String> {}
    pub fn rule_order_key(
        table_name: &str,
        table: &toml_edit::Table,
    ) -> Result<RuleOrderKey, Error> {
    }
}

// no test_usage necessary
