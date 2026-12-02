use atomic_delegate_macros::atomic_delegates;

use crate::CanonicalBlock;
use crate::Error;
use crate::IsChanged;
use crate::RuleGroup;
use crate::RuleOrderKey;

pub(crate) const HEADER: &str = "# CRITICAL (agents): never change this file unless the user asked for that change in this\n# conversation. A lint error is fixed in the code, not here. Workspace layout: the root\n# `lele.toml` holds the shared workspace.rules tables; each member crate's own `lele.toml`\n# holds `[package]` plus per-rule entries (`workspace = true` inherits the shared table)\n# and that crate's facts. A rule runs only if its table is listed; `lele-lint --check`\n# validates this file.\n";

pub struct ConfigFormat;

#[atomic_delegates]
impl ConfigFormat {
    pub fn format_text(original: &str) -> Result<String, Error> {}
    pub fn format_file(path: &std::path::Path, check: bool) -> Result<IsChanged, Error> {}
    pub fn order_document(doc: &mut toml_edit::DocumentMut) -> Result<(), Error> {}
}

impl ConfigFormat {
    pub(crate) fn assign_one_block(
        doc: &mut toml_edit::DocumentMut,
        block: CanonicalBlock,
        next: usize,
    ) -> Result<usize, Error> {
        match block {
            CanonicalBlock::Workspace => Ok(ConfigFormat::assign_workspace(doc, next)),
            CanonicalBlock::WorkspaceRules => ConfigFormat::assign_workspace_rules(doc, next),
            CanonicalBlock::WorkspaceHonesty => {
                Ok(ConfigFormat::assign_workspace_honesty(doc, next))
            }
            CanonicalBlock::WorkspaceLinter => Ok(ConfigFormat::assign_workspace_linter(doc, next)),
            CanonicalBlock::Package => Ok(ConfigFormat::assign_named(doc, "package", next)),
            CanonicalBlock::Rules => ConfigFormat::assign_rules(doc, next),
            CanonicalBlock::CrateFacts => Ok(ConfigFormat::assign_crate_facts(doc, next)),
            CanonicalBlock::Project => Ok(ConfigFormat::assign_project(doc, next)),
            CanonicalBlock::Honesty => Ok(ConfigFormat::assign_named(doc, "honesty", next)),
            CanonicalBlock::Local => Ok(ConfigFormat::assign_locals(doc, next)),
        }
    }
}

#[atomic_delegates]
impl ConfigFormat {
    pub(crate) fn assign_block(table: &mut toml_edit::Table, next: usize) -> usize {}
    pub(crate) fn assign_project(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {}
    pub(crate) fn assign_workspace(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {}
    pub(crate) fn assign_workspace_rules(
        doc: &mut toml_edit::DocumentMut,
        next: usize,
    ) -> Result<usize, Error> {
    }
    pub(crate) fn assign_workspace_honesty(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {
    }
    pub(crate) fn assign_workspace_linter(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {}
    pub(crate) fn assign_crate_facts(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {}
    pub(crate) fn assign_named(doc: &mut toml_edit::DocumentMut, name: &str, next: usize) -> usize {
    }
    pub(crate) fn assign_locals(doc: &mut toml_edit::DocumentMut, next: usize) -> usize {}
    pub(crate) fn assign_rules(
        doc: &mut toml_edit::DocumentMut,
        next: usize,
    ) -> Result<usize, Error> {
    }
    pub(crate) fn rule_group(code: &str) -> RuleGroup {}
    pub(crate) fn rule_number(code: &str) -> Result<u32, Error> {}
    pub(crate) fn code_from_comment(table: &toml_edit::Table) -> Option<String> {}
    pub(crate) fn rule_order_key(
        table_name: &str,
        table: &toml_edit::Table,
    ) -> Result<RuleOrderKey, Error> {
    }
    pub(crate) fn take_items(table: &mut toml_edit::Table) -> Vec<(String, toml_edit::Item)> {}
    pub(crate) fn drop_default_level(table: &mut toml_edit::Table) {}
    pub(crate) fn normalize_rule_decor(table: &mut toml_edit::Table) {}
    pub(crate) fn namespace_rank(namespace: &toml_edit::Table) -> RuleGroup {}
    pub(crate) fn reorder_namespace(namespace: &mut toml_edit::Table) -> Result<(), Error> {}
    pub(crate) fn reorder_rules(rules: &mut toml_edit::Table) -> Result<(), Error> {}
}

#[cfg(test)]
mod tests {
    use super::ConfigFormat;
    use crate::CanonicalBlock;

    #[test]
    fn test_usage() {
        let mut doc: toml_edit::DocumentMut =
            "[lele.project]\nexclude = [\"target\"]\n".parse().unwrap();
        let next = ConfigFormat::assign_one_block(&mut doc, CanonicalBlock::Project, 0).unwrap();
        assert_eq!(next, 1);
    }

    #[test]
    fn header_describes_workspace_layout() {
        assert!(super::HEADER.contains("never change this file"));
        assert!(super::HEADER.contains("workspace.rules"));
        assert!(super::HEADER.contains("workspace = true"));
        assert!(super::HEADER.contains("lele-lint --check"));
        assert!(!super::HEADER.contains("sync"));
        assert!(!super::HEADER.contains("locked"));
    }
}
